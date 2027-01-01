#!/usr/bin/env python3
"""Exercise offline cutover on a dedicated, freshly initialized g5import* fixture."""
import secrets
from migrate import Refused, identifier, mysql, parser, run


def expect_refusal(args, label):
    try:
        run(args)
    except Refused as error:
        if label not in str(error):
            raise
        print("rejected",label)
        return
    raise Refused("unexpected success: "+label)


def main():
    args = parser().parse_args()
    dst = identifier(args.target)
    if not dst.startswith('g5import'):
        raise Refused('use a disposable g5import* schema')
    args.dns = args.read_keys = True
    args.commit = None
    args.offset = 480
    src = args.source = 'rd_fixture_'+secrets.token_hex(7)
    mysql(args,f"CREATE DATABASE {src} CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;")
    try:
        tables = """sys_user dnsr1_user_profile dnsr1_user_member dnsr1_tenant dnsr1_member_group
          dnsr1_point_account dnsr1_point_ledger dnsr1_domain dnsr1_domain_plan dnsr1_dns_record
          dnsr1_dns_pause_window""".split()
        setup = [f"USE {src}"] + [f"CREATE TABLE {t} LIKE {dst}.{t}" for t in tables]
        setup.extend(f"INSERT INTO {t} SELECT * FROM {dst}.{t}" for t in tables[:6])
        setup.append(f"""
        INSERT INTO sys_user(user_id,user_name,nick_name,password)
            SELECT 42,'migration42','Test',password FROM {dst}.sys_user WHERE user_id=1;
        INSERT INTO dnsr1_user_profile(user_id) VALUES(42);
        INSERT INTO dnsr1_user_member(user_id,group_id) VALUES(42,1);
        INSERT INTO dnsr1_point_account(user_id,balance,last_ledger_id) VALUES(42,11.0001,9);
        INSERT INTO dnsr1_point_ledger(id,ledger_no,user_id,biz_type,direction,change_points,balance_before,balance_after)
            VALUES(5,'fixture5',42,'BONUS',1,12.0001,0,12.0001),(9,'fixture9',42,'DNS',2,1,12.0001,11.0001);
        INSERT INTO dnsr1_domain(id,domain_name) VALUES(3,'example.test');
        INSERT INTO dnsr1_dns_record(id,record_no,user_id,domain_id,fqdn,record_type,record_value,status,expire_time)
            VALUES(7,'fixture7',42,3,'example.test','A','192.0.2.1',1,'2030-01-01 08:00:00');
        INSERT INTO dnsr1_dns_pause_window(record_id,record_no,user_id,domain_id,fqdn,paused_at)
            VALUES(7,'fixture7',42,3,'example.test','2026-01-01 08:00:00');
        CREATE TABLE dnsr1_pages_project(record_id BIGINT,fqdn VARCHAR(253),detached INT) ENGINE=InnoDB;
        INSERT INTO dnsr1_pages_project VALUES(7,'example.test',0);
        CREATE TABLE dnsr1_legacy_api_token(id BIGINT,user_id BIGINT,token_hash CHAR(64),status CHAR(1)) ENGINE=InnoDB;
        INSERT INTO dnsr1_legacy_api_token VALUES(8,42,SHA2(RAND(),256),'0');
        CREATE TABLE rustdns_session(id BIGINT PRIMARY KEY) ENGINE=InnoDB;
        INSERT INTO rustdns_session VALUES(1);
        """)
        mysql(args,';\n'.join(setup))
        expect_refusal(args,'hosted bindings')
        mysql(args,f"UPDATE {src}.dnsr1_pages_project SET detached=1; UPDATE {src}.dnsr1_point_account SET balance=0 WHERE user_id=42;")
        expect_refusal(args,'journal closing balance')
        mysql(args,f"UPDATE {src}.dnsr1_point_account SET balance=11.0001 WHERE user_id=42;")
        print(run(args).splitlines()[-1])
        args.commit = dst
        print(run(args).splitlines()[-2:])
        expect_refusal(args,'fresh admin')
        result = mysql(args,f"""USE {dst};SELECT COUNT(*) FROM sys_user u JOIN {src}.sys_user s USING(user_id)
            WHERE BINARY u.password=BINARY s.password AND u.auth_version=1 AND
            (SELECT COUNT(*) FROM rustdns_session)=0 AND
            (SELECT COUNT(*) FROM dnsr1_point_ledger)=2 AND
            (SELECT balance FROM dnsr1_point_account WHERE user_id=42)=11.0001 AND
            (SELECT COUNT(*) FROM dnsr1_dns_record WHERE status=1 AND expire_time='2030-01-01 00:00:00')=1 AND
            (SELECT COUNT(*) FROM dnsr1_dns_pause_window WHERE paused_at='2026-01-01 00:00:00')=1 AND
            (SELECT COUNT(*) FROM rustdns_api_key WHERE JSON_UNQUOTE(JSON_EXTRACT(scopes_json,'$[0]'))='dnsRead')=1;""")
        if result!='2':
            raise Refused("post-commit mismatch")
        print("IDs, bcrypt, session isolation, journal, paused DNS, UTC, key scope and retry guard passed")
    finally:
        mysql(args,f"DROP DATABASE {src};")


if __name__ == '__main__':
    main()
