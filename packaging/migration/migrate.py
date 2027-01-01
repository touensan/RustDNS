#!/usr/bin/env python3
"""Offline, single-server import. Use a disposable snapshot and a stopped fresh install."""
import argparse
import os
from pathlib import Path
import re
import subprocess
import sys


class Refused(Exception):
    pass


def identifier(value):
    if not re.fullmatch('[a-z][a-z0-9_]{0,62}', value) or value in {
        'mysql', 'sys', 'information_schema', 'performance_schema'
    }:
        raise Refused("use a dedicated lower-case schema name")
    return value


def mysql(args, sql):
    # No --force, no reconnect, no SQL or client diagnostics in the report.
    # An error closes the single connection, rolling back all target DML.
    options = '--no-defaults'
    if args.defaults:
        file = Path(args.defaults)
        if file.is_symlink() or not file.is_file() or file.stat().st_mode & 0o077:
            raise Refused('use a private client option file')
        options = '--defaults-file=' + str(file.resolve())
    env = {k: v for k, v in os.environ.items() if not k.startswith('MYSQL')}
    env['MYSQL_TEST_LOGIN_FILE'] = '/dev/null'
    result = subprocess.run(['mysql', options, '--protocol=SOCKET', '--socket='+args.socket,
                             '--skip-reconnect', '--skip-force', '--local-infile=0',
                             '--default-character-set=utf8mb4', '-B', '-N', '--binary-mode'],
                            input=sql, text=True, capture_output=True, env=env)
    if result.returncode:
        last = result.stdout.splitlines()[-1:] or ['connect/schema check']
        code = re.search(r'ERROR (\d+)', result.stderr)
        raise Refused(f"{last[0]} (MySQL {code[1] if code else 'client error'})")
    return result.stdout.strip()


def metadata(args, name):
    lines = mysql(args, f"""SELECT TABLE_NAME,COLUMN_NAME FROM information_schema.COLUMNS
                            WHERE TABLE_SCHEMA='{name}'""").splitlines()
    out = {}
    for line in lines:
        table, col = line.split('\t')
        identifier(table)
        out.setdefault(table, set()).add(col)
    if not out:
        raise Refused('missing or empty schema')
    return out


def run(args):
    src, dst = identifier(args.source), identifier(args.target)
    if src == dst or (args.commit and args.commit != dst):
        raise Refused('source, destination or commit confirmation invalid')
    cols, target = metadata(args, src), metadata(args, dst)
    if len(target) != 63 or 'rustdns_schema_migration' in cols:
        raise Refused('expected legacy snapshot and Wave 4 schema v13')
    statements = [f"USE {dst}", "SET SESSION sql_mode='STRICT_ALL_TABLES,NO_ZERO_DATE,NO_ZERO_IN_DATE,ERROR_FOR_DIVISION_BY_ZERO'",
                  "SET time_zone='+00:00'", "SET SESSION innodb_lock_wait_timeout=8",
                  "CREATE TEMPORARY TABLE migration_guard (id INT PRIMARY KEY) ENGINE=InnoDB",
                  "INSERT INTO migration_guard VALUES (1)",
                  f"SET @locked=GET_LOCK(CONCAT('rustdns_mig_',LEFT(SHA2('{dst}',256),48)),0)",
                  "SET TRANSACTION ISOLATION LEVEL REPEATABLE READ", "START TRANSACTION WITH CONSISTENT SNAPSHOT"]
    emit = statements.append

    def phase(label):
        emit(f"SELECT 'check {label}'")

    def require(label, condition):
        phase(label)
        emit(f"INSERT INTO migration_guard SELECT 1 WHERE NOT COALESCE(({condition}),0)")

    def reject(label, query):
        require(label, f"NOT EXISTS(SELECT 1 FROM {query})")

    require("exclusive importer", "@locked=1")
    reject("InnoDB physical tables", f"information_schema.TABLES WHERE TABLE_SCHEMA IN ('{src}','{dst}') AND (TABLE_TYPE<>'BASE TABLE' OR ENGINE<>'InnoDB')")
    reject("no target triggers", "information_schema.TRIGGERS WHERE TRIGGER_SCHEMA=DATABASE()")
    require("schema version", "(SELECT COUNT(*) FROM rustdns_schema_migration WHERE state='applied' AND (version BETWEEN 1 AND 13 OR version=999000001))=14")
    require("fresh admin", """(SELECT COUNT(*) FROM sys_user u
        JOIN sys_user_role r ON r.user_id=u.user_id AND r.role_id=1
        JOIN dnsr1_user_profile p ON p.user_id=u.user_id AND p.tenant_id=0
        JOIN dnsr1_user_member m ON m.user_id=u.user_id AND m.tenant_id=0 AND m.group_id=1
        JOIN dnsr1_member_group g ON g.id=m.group_id AND g.tenant_id=0 AND g.group_code='DEFAULT'
        WHERE u.user_id=1 AND u.auth_version=0 AND u.login_date IS NULL AND u.status='0' AND u.del_flag='0')=1""")
    require("default roles", "(SELECT COUNT(*) FROM sys_role WHERE (role_id=1 AND role_key='admin') OR (role_id=2 AND role_key='common'))=2")
    require("zero initial balance", "(SELECT COUNT(*) FROM dnsr1_point_account WHERE user_id=1 AND balance=0 AND frozen_balance=0 AND version=0 AND last_ledger_id IS NULL)=1")
    seed = {'rustdns_schema_migration': 14, 'sys_user': 1, 'sys_user_role': 1,
            'dnsr1_user_profile': 1, 'dnsr1_member_group': 1, 'dnsr1_user_member': 1,
            'dnsr1_point_account': 1, 'dnsr1_system_config': 4, 'sys_config': 5,
            'sys_role': 2, 'sys_dept': 1, 'dnsr1_record_type': 8}
    for table in sorted(target.keys() - {'sys_dict_type','sys_dict_data','sys_menu','sys_role_menu'}):
        require("fresh "+table, f"(SELECT COUNT(*) FROM {table})={seed.get(table,0)}")
    require("source administrator", f"(SELECT COUNT(*) FROM {src}.sys_user WHERE user_id=1 AND status='0' AND del_flag='0')=1")
    reject("valid bcrypt and positive IDs", f"""{src}.sys_user WHERE user_id<=0 OR password IS NULL OR
        CHAR_LENGTH(password)<>60 OR NOT (password REGEXP '^[$]2[aby][$](0[4-9]|1[0-6])[$][./A-Za-z0-9]{{53}}$')""")
    # Only controlled scalar counts leave MySQL, including for every excluded table.
    for table in sorted(cols):
        emit(f"SELECT 'inventory {table}',COUNT(*) FROM {src}.`{table}`")
    if 'del_flag' in cols.get('dnsr1_user_profile', ()):
        reject("deleted profile with active login", f"""{src}.dnsr1_user_profile p
            JOIN {src}.sys_user u USING(user_id) WHERE p.del_flag<>'0' AND u.del_flag='0'""")
    for table in ('sys_user_role','dnsr1_user_member','dnsr1_user_profile','dnsr1_point_account','sys_user','dnsr1_member_group'):
        emit(f"DELETE FROM {table}")

    def copy(table, fields, key='id', source=None, where='', **extra):
        mapping = {k: 's.'+k for k in fields.split()}
        mapping.update(extra)
        query = ','.join(f'{v} AS {k}' for k,v in mapping.items())
        query = f"SELECT {query} FROM {src}.{source or table} s {where}"
        phase('copy '+table)
        emit(f"INSERT INTO {table} ({','.join(mapping)}) {query}")
        require('row count '+table, f"(SELECT COUNT(*) FROM {table})=(SELECT COUNT(*) FROM ({query}) q)")
        # Compare all projected fields, preserving NULL and case at the byte level for text.
        bytewise = {'password','user_name','email','ledger_no','record_no','record_value','fqdn','key_hash'}
        checks = [f"NOT (CAST(t.{k} AS BINARY)<=>CAST(q.{k} AS BINARY))" if k in bytewise
                  else f"NOT (t.{k}<=>q.{k})" for k in mapping]
        reject('reconcile '+table, f"({query}) q LEFT JOIN {table} t ON t.{key}=q.{key} WHERE t.{key} IS NULL OR " + ' OR '.join(checks))
        emit(f"SELECT 'verified {table}',COUNT(*) FROM {table}")

    def time(field='create_time'):
        return f"TIMESTAMPADD(MINUTE,{-args.offset},s.{field})"

    copy('sys_user','user_id user_name nick_name password status del_flag', 'user_id',
         auth_version='1', email="NULLIF(TRIM(s.email),'')", phonenumber="COALESCE(s.phonenumber,'')",
         sex="COALESCE(s.sex,'2')", create_time=time())
    copy('sys_user_role','user_id','user_id',source='sys_user',role_id='IF(s.user_id=1,1,2)')
    copy('dnsr1_tenant','id owner_user_id tenant_code tenant_name tenant_type commission_rate status del_flag',
         bind_domain="NULLIF(s.bind_domain,'')", expire_time=time('expire_time'),create_time=time())
    copy('dnsr1_user_profile','user_id parent_user_id user_category realname_status phone_auth_status status',
         'user_id',tenant_id='COALESCE(s.tenant_id,0)')
    copy('dnsr1_member_group','id tenant_id group_code group_name lowest_points sold_points discount_rate max_records require_real_name allow_hidden_domain default_flag status sort_order',
         where="WHERE s.del_flag='0'" if 'del_flag' in cols.get('dnsr1_member_group',()) else '')
    copy('dnsr1_user_member','id user_id group_id tenant_id status',
         where="WHERE s.del_flag='0'" if 'del_flag' in cols.get('dnsr1_user_member',()) else '',
         start_time=time('start_time'),expire_time=time('expire_time'))
    require("platform admin", "(SELECT COUNT(*) FROM dnsr1_user_profile WHERE user_id=1 AND tenant_id=0)=1")
    require("default membership", "(SELECT COUNT(*) FROM dnsr1_member_group WHERE tenant_id=0 AND status='0' AND default_flag=1)=1")
    reject("user profile", "sys_user u LEFT JOIN dnsr1_user_profile p USING(user_id) WHERE p.user_id IS NULL")
    reject("tenant owner", "dnsr1_tenant t LEFT JOIN sys_user u ON u.user_id=t.owner_user_id WHERE u.user_id IS NULL")
    reject("profile tenant", """dnsr1_user_profile p LEFT JOIN sys_user u USING(user_id)
        LEFT JOIN dnsr1_tenant t ON t.id=p.tenant_id WHERE u.user_id IS NULL OR (p.tenant_id<>0 AND t.id IS NULL)""")
    reject("membership", """dnsr1_user_member m LEFT JOIN dnsr1_user_profile p ON m.user_id=p.user_id AND m.tenant_id=p.tenant_id
        LEFT JOIN dnsr1_member_group g ON m.group_id=g.id AND g.tenant_id IN (0,m.tenant_id) WHERE p.user_id IS NULL OR g.id IS NULL""")
    copy('dnsr1_point_account','user_id balance frozen_balance version last_ledger_id','user_id',
         create_time=time(),update_time=f"COALESCE({time('update_time')},{time()})")
    if 'tenant_id' in cols.get('dnsr1_point_account', ()):
        reject("account tenant", f"""{src}.dnsr1_point_account a JOIN dnsr1_user_profile p USING(user_id)
            WHERE COALESCE(a.tenant_id,0)<>p.tenant_id""")
    reject("ledger direction", f"{src}.dnsr1_point_ledger WHERE direction NOT IN (1,2) OR change_points<0")
    copy('dnsr1_point_ledger','id ledger_no user_id biz_type change_points balance_before balance_after related_order_no related_id description',
         tenant_id='COALESCE(s.tenant_id,0)',direction="IF(s.direction=1,'IN','OUT')",create_time=time())
    reject("account owner", "dnsr1_point_account a LEFT JOIN sys_user u USING(user_id) WHERE u.user_id IS NULL")
    reject("missing balance", "sys_user u LEFT JOIN dnsr1_point_account a USING(user_id) WHERE a.user_id IS NULL")
    reject("journal arithmetic", """dnsr1_point_ledger l LEFT JOIN dnsr1_user_profile p USING(user_id)
        WHERE p.user_id IS NULL OR p.tenant_id<>l.tenant_id OR balance_before+IF(direction='IN',change_points,-change_points)<>balance_after""")
    reject("journal continuity", """dnsr1_point_ledger l JOIN dnsr1_point_ledger prev
        ON prev.id=(SELECT MAX(x.id) FROM dnsr1_point_ledger x WHERE x.user_id=l.user_id AND x.id<l.id)
        WHERE prev.balance_after<>l.balance_before""")
    reject("journal closing balance", """dnsr1_point_account a LEFT JOIN dnsr1_point_ledger l ON a.last_ledger_id=l.id
        WHERE NOT (a.last_ledger_id<=>(SELECT MAX(x.id) FROM dnsr1_point_ledger x WHERE x.user_id=a.user_id))
        OR (a.last_ledger_id IS NULL AND (a.balance<>0 OR a.frozen_balance<>0))
        OR (a.last_ledger_id IS NOT NULL AND (l.user_id<>a.user_id OR l.balance_after<>a.balance))""")
    if args.dns:
        dns(src, cols, copy, reject, time)
    if args.read_keys:
        reject("unusable token", f"{src}.dnsr1_legacy_api_token WHERE token_hash NOT REGEXP '^[0-9a-fA-F]{{64}}$'")
        copy('rustdns_api_key','id user_id',source='dnsr1_legacy_api_token',
             where='JOIN dnsr1_user_profile p ON s.user_id=p.user_id',
             tenant_id='p.tenant_id',key_prefix="'legacy'",key_hash='UNHEX(s.token_hash)',
             name="'Imported read-only'",scopes_json="JSON_ARRAY('dnsRead')",
             revoked_at="IF(s.status='0',NULL,'1970-01-01 00:00:00')")
        require("key owners",f"(SELECT COUNT(*) FROM rustdns_api_key)=(SELECT COUNT(*) FROM {src}.dnsr1_legacy_api_token)")
    reject("no sessions", "rustdns_session")
    emit("SELECT 'assets',COUNT(*),SUM(balance),SUM(frozen_balance) FROM dnsr1_point_account")
    emit("COMMIT" if args.commit else "ROLLBACK")
    emit("SELECT 'committed'" if args.commit else "SELECT 'rolled back'")
    return mysql(args, ';\n'.join(statements)+';\n')


def dns(src, cols, copy, reject, time):
    if 'dnsr1_pages_project' in cols:
        reject('hosted bindings', f"""{src}.dnsr1_pages_project p JOIN {src}.dnsr1_dns_record r
            ON p.record_id=r.id OR p.fqdn=r.fqdn WHERE p.detached=0 AND r.del_flag='0'""")
    if 'dnsr1_pages_hold' in cols:
        reject('reserved bindings', f"{src}.dnsr1_pages_hold h JOIN {src}.dnsr1_dns_record r ON h.fqdn=r.fqdn WHERE r.del_flag='0'")
    if 'dnsr1_dns_sync_task' in cols:
        reject('unfinished DNS tasks',f"{src}.dnsr1_dns_sync_task WHERE status IS NULL OR status NOT IN ('SUCCESS','DONE','CANCELLED')")
    copy('dnsr1_domain','id aggregate_domain_id domain_name provider_code provider_type filing_number filing_type base_points require_real_name shared blocked_prefixes group_id hidden_status tag price_mode discount_template_id status sort_order tenant_id del_flag',
         create_time=time())
    if 'dnsr1_discount_template' in cols:
        copy('dnsr1_discount_template','id template_name activity_name monthly_rate quarterly_rate semiannual_rate yearly_rate status sort_order tenant_id del_flag',create_time=time())
    reject("domain ownership and pricing", """dnsr1_domain d LEFT JOIN dnsr1_tenant t ON t.id=d.tenant_id
        LEFT JOIN dnsr1_discount_template c ON c.id=d.discount_template_id AND c.tenant_id=d.tenant_id
        WHERE (d.tenant_id<>0 AND t.id IS NULL) OR (COALESCE(d.discount_template_id,0)<>0 AND c.id IS NULL)""")
    copy('dnsr1_domain_plan','id domain_id plan_name days lowest_points sold_points renewal_points merchant_points status sort_order tenant_id del_flag')
    reject("plan ownership", """dnsr1_domain_plan p LEFT JOIN dnsr1_domain d ON d.id=p.domain_id AND d.tenant_id=p.tenant_id
        WHERE d.id IS NULL""")
    copy('dnsr1_dns_record','id record_no user_id domain_id plan_id aggregate_record_id host_record fqdn main_domain provider_type record_type record_line record_value ttl status sync_status tag pause_reason ssl_enabled force_https ssl_status tenant_id del_flag',
         active_fqdn="IF(s.del_flag='0',s.fqdn,NULL)",expire_time=time('expire_time'),create_time=time(),update_time=time('update_time'))
    reject("record ownership", """dnsr1_dns_record r LEFT JOIN dnsr1_user_profile p
        ON p.user_id=r.user_id AND p.tenant_id=r.tenant_id LEFT JOIN dnsr1_domain d
        ON d.id=r.domain_id AND d.tenant_id=r.tenant_id LEFT JOIN dnsr1_domain_plan a
        ON a.id=r.plan_id AND a.domain_id=d.id WHERE p.user_id IS NULL OR d.id IS NULL
        OR (COALESCE(r.plan_id,0)<>0 AND a.id IS NULL) OR r.status NOT IN (0,1,2)""")
    if 'dnsr1_dns_pause_window' in cols:
        reject("pending pause task", f"{src}.dnsr1_dns_pause_window WHERE task_id IS NOT NULL")
        copy('dnsr1_dns_pause_window','id record_id',where="JOIN dnsr1_dns_record r ON r.id=s.record_id AND r.status=1 AND r.del_flag='0'",
             paused_at=time('paused_at'),record_no='r.record_no',fqdn='r.fqdn',user_id='r.user_id',
             tenant_id='r.tenant_id',domain_id='r.domain_id')
    reject("missing pause timestamp", """dnsr1_dns_record r LEFT JOIN dnsr1_dns_pause_window w
        ON r.id=w.record_id WHERE r.status=1 AND r.del_flag='0' AND w.record_id IS NULL""")


def parser():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--socket',required=True)
    p.add_argument('--defaults',help='private MySQL client file, never a password')
    p.add_argument('--target',required=True)
    return p


if __name__ == '__main__':
    p = parser()
    p.add_argument('--source',required=True)
    p.add_argument('--offset',required=True,type=int,help='fixed minutes east of UTC in source DATETIME fields')
    p.add_argument('--dns',action='store_true')
    p.add_argument('--read-keys',action='store_true')
    p.add_argument('--commit',metavar='TARGET',help='repeat target name to commit, default rollback')
    args = p.parse_args()
    if not -720 <= args.offset <= 840:
        p.error('invalid time offset')
    try:
        for line in run(args).splitlines():
            if not line.startswith('check '):
                print(line)
    except Refused as e:
        sys.exit(f"Stopped. Check database state before retrying. {e}")
