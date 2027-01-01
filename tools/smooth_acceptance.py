"""Isolated Linux fixture. Run inside a fresh /tmp/claude-build.* directory.
python3 -B smooth_acceptance.py OLD_DIR NEW_DIR MYSQLD NGINX
Both package directories must contain rustdns and public. Requires MySQL 5.7.43+ or 8.
SMOOTH_SUITE: overlap (default), dns, dnsstop, live, direct, oldmail, assets, legacy.
For OpenResty set FIXTURE_LUA_PATH to the library directory. Browser runs need
PLAYWRIGHT_PATH and CHROMIUM_PATH. Run all suites in separate capped scopes.
Use FIXTURE_PACKAGING for an extracted script outside the source tree.
"""
import concurrent.futures as futures
import contextlib
import email
import http.client
import http.server
from urllib.parse import parse_qs
import json
import os
from pathlib import Path
import queue
import re
import secrets
import signal
import socket
import socketserver
import subprocess as sp
import sys
import tempfile
import threading
import time

HOST = "127.0.0.1"
inbox = queue.Queue()
hold = threading.Event()
accepted = threading.Event()


class SMTP(socketserver.StreamRequestHandler):
    def handle(self):
        self.connection.settimeout(12)
        self.wfile.write(b"220 test\r\n")
        while line := self.rfile.readline():
            reply = b"250 OK"
            if line.startswith(b"QUIT"):
                return
            if line.startswith(b"EHLO"):
                reply = b"250-localhost\r\n250 AUTH PLAIN"
            if line.startswith(b"AUTH"):
                reply = b"235 Accepted"
            if line.startswith(b"DATA"):
                self.wfile.write(b"354 Send\r\n")
                raw = bytearray()
                while part := self.rfile.readline():
                    if part == b".\r\n":
                        break
                    raw.extend(part)
                inbox.put(email.message_from_bytes(bytes(raw)))
                if hold.is_set():
                    accepted.set()
                    time.sleep(2)
            self.wfile.write(reply + b"\r\n")


def port():
    with socket.socket() as sock:
        sock.bind((HOST, 0))
        return sock.getsockname()[1]


def wait(check, seconds=30):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        try:
            if check():
                return
        except (OSError, http.client.HTTPException, sp.CalledProcessError):
            pass
        time.sleep(.1)
    raise TimeoutError("fixture not ready")


def request(p, path="/ready", token=None, body=None):
    with contextlib.closing(http.client.HTTPConnection(HOST, p, timeout=15)) as conn:
        headers = {"Content-Type": "application/json"}
        if token:
            headers["Authorization"] = "Bearer " + token
        conn.request("POST" if body else "GET", path, json.dumps(body) if body else None, headers)
        res = conn.getresponse()
        data = res.read()
        if res.status != 200:
            raise OSError("HTTP %s" % res.status)
        if path.startswith("/profile/"):
            return data
        obj = json.loads(data)
        assert obj.get("code", 200) == 200, path
        return obj


def stop(proc):
    if proc.poll() is None:
        start = time.monotonic()
        proc.terminate()
        try:
            code = proc.wait(30)
        except sp.TimeoutExpired:
            proc.kill()
            proc.wait()
            raise
        print(Path(proc.args[0]).name, proc.pid, "exit", code,
              "seconds", round(time.monotonic() - start, 3), flush=True)
        assert code == 0


def run(root, stack, old, new, mysqld, nginx):
    ports = set()
    while len(ports) < 4:
        ports.add(port())
    a, b, front, db = ports
    sock = root / "mysql.sock"
    env = {"PATH": os.environ["PATH"], "HOME": str(root), "TMPDIR": str(root)}
    def launch(args, **kw):
        proc = sp.Popen(args, stdout=sp.DEVNULL, stderr=sp.DEVNULL, **kw)
        stack.callback(stop, proc)
        return proc

    scope = ["systemd-run", "--scope", "--quiet", "-p", "MemoryMax=1G", "-p",
             "MemorySwapMax=512M", "-p", "CPUWeight=20", "nice", "-n", "10"]
    options = scope + [mysqld, "--no-defaults", "--datadir="+str(root/"db"),
               "--socket="+str(sock), "--bind-address="+HOST, "--port="+str(db),
               "--pid-file="+str(root/"mysql.pid"), "--default-time-zone=+00:00", "--loose-mysqlx=OFF", "--skip-log-bin", "--innodb-log-file-size=16M", "--innodb-flush-log-at-trx-commit=2",
               "--innodb-buffer-pool-size=128M", "--secure-file-priv=NULL"]
    if os.getuid() == 0:
        options.append("--user=root")
    sp.run(options+["--initialize-insecure"], env=env, check=True, stderr=sp.DEVNULL)
    server = launch(options, env=env)
    def sql(statement):
        assert server.poll() is None and sock.is_socket()
        return sp.check_output(["mysql", "--no-defaults", "--protocol=socket", "-S", str(sock),
                                "-uroot", "-BN"], input=statement, text=True, env=env,
                               stderr=sp.DEVNULL).strip()
    wait(lambda: sock.is_socket() and sql("SELECT 1") == "1")
    assert Path(sql("SELECT @@datadir")).resolve() == root/"db"
    dbpass = secrets.token_hex(20)
    sql("CREATE DATABASE fixture CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci; "
        "CREATE USER 'fixture'@'127.0.0.1' IDENTIFIED BY '"+dbpass+"'; "
        "GRANT ALL ON fixture.* TO 'fixture'@'127.0.0.1'")
    def query(stmt):
        return sql("USE fixture; "+stmt)

    smtp = stack.enter_context(socketserver.ThreadingTCPServer((HOST, 0), SMTP))
    threading.Thread(target=smtp.serve_forever, daemon=True).start()
    stack.callback(smtp.shutdown)
    password = "Aa1!"+secrets.token_hex(7)
    account = {"username": "admin", "password": password}
    def start(package, p, first=False, reject=False, dns=None, extra=None):
        config = dict(env, HOST=HOST, PORT=str(p), DATA_DIR=str(root/"data"),
                      RUSTDNS_DB_HOST=HOST, RUSTDNS_DB_PORT=str(db), RUSTDNS_DB_NAME="fixture",
                      RUSTDNS_DB_USER="fixture", RUSTDNS_DB_PASSWORD=dbpass,
                      RUSTDNS_MAIL_ALLOW_LOOPBACK="1", RUSTDNS_CLEANUP_EXPIRY="1")
        if dns:
            config.update(RUSTDNS_AGGREGATE_DNS_ENABLED="1",
                          RUSTDNS_AGGREGATE_DNS_URL=f"http://{HOST}:{dns}",
                          RUSTDNS_AGGREGATE_DNS_UID="1", RUSTDNS_AGGREGATE_DNS_SECRET=secrets.token_hex(16),
                          RUSTDNS_SYNC_POLL_SECS="1")
        config.update(extra or {})
        if first:
            config.update(RUSTDNS_ADMIN_USERNAME=account["username"],
                          RUSTDNS_ADMIN_EMAIL="admin@example.test", RUSTDNS_ADMIN_PASSWORD=password)
        proc = launch([package/"rustdns"], cwd=package, env=config)
        if reject:
            assert proc.wait(15) != 0
            return
        def ready():
            assert proc.poll() is None, "early application exit"
            return request(p)["dbOk"]
        wait(ready)
        return proc

    suite = os.environ.get("SMOOTH_SUITE", "overlap")
    left = start(old if suite == "overlap" else new, a, True)
    query("UPDATE sys_config SET config_value='false' WHERE config_key='sys.account.captchaEnabled';"
          "UPDATE sys_config SET config_value='true' WHERE config_key='sys.account.registerUser'")
    if suite == "assets":
        peer = start(old, b)
        # Keep the released HTML alive while routing subsequent calls to the candidate.
        browser = """
        const {chromium}=require(process.env.PLAYWRIGHT_PATH)
        ;(async()=>{
          const browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH,
            args:['--no-sandbox','--disable-dev-shm-usage','--disable-background-networking']})
          try {
            const page=await browser.newPage()
            let origin=process.env.OLD
            await page.route('**/*',route=>{
              const u=new URL(route.request().url())
              if(u.origin!==process.env.OLD) return route.abort()
              return route.continue({url:origin+u.pathname+u.search})
            })
            await page.goto(process.env.OLD+'/login',{waitUntil:'networkidle'})
            await page.locator('input[type=password]').first().waitFor({timeout:8000})
            origin=process.env.NEW
            const success=await page.evaluate(async password=>{
              const r=await fetch('/prod-api/login',{method:'POST',headers:{'Content-Type':'application/json'},
                body:JSON.stringify({username:'admin',password})})
              return (await r.json()).code===200
            },process.env.FIXTURE_INPUT)
            if(!success)throw Error('old page submission failed')
            console.log('old login page submitted after switch')
            await page.reload({waitUntil:'networkidle'})
            const dialog=page.waitForEvent('dialog',{timeout:6000})
            await page.evaluate(()=>{let s=document.createElement('script')
              s.src='/static/js/chunk-gone.abcdef01.js'
              document.head.appendChild(s)})
            const prompt=await dialog
            if(!prompt.message().includes('是否刷新'))throw Error('refresh prompt missing')
            await prompt.dismiss()
            await page.locator('input[type=password]').first().waitFor({timeout:8000})
            console.log('missing chunk prompted refresh; cancel kept form')
          } finally {await browser.close()}
        })().catch(e=>{console.error(e.name);process.exitCode=1})
        """
        sp.run(["node22","-e",browser],check=True,timeout=80,env=dict(os.environ,
               OLD=f"http://{HOST}:{b}", NEW=f"http://{HOST}:{a}", FIXTURE_INPUT=password))
        return
    if suite == "legacy":
        scripts = Path(os.environ.get("FIXTURE_PACKAGING", Path(__file__).resolve().parents[1]/"packaging"))
        base = f"http://{HOST}:{a}"
        settings = dict(env, G3_PORT=str(a), G3_PASSWORD=password,
                        NOTICE_TEST_DATA_DIR=str(root/"data"), PYTHONDONTWRITEBYTECODE="1")
        tokens = [request(a, "/prod-api/login", body=account)["token"]]
        for name in ("visitor4", "tenant4"):
            member = dict(username=name, password=password[:18], email=name+"@example.test")
            request(a, "/prod-api/register", body=member)
            tokens.append(request(a, "/prod-api/login", body=member)["token"])
        settings.update(zip(("G2_ADMIN","G2_USER","G2_PEER"), tokens))
        failures = []
        cases = ("mvp","wave2","wave3","org","sheets","tenant","notice","wave4","wave5")
        selected = os.environ.get("FIXTURE_CASES", ",".join(cases)).split(",")
        assert set(selected).issubset(cases)
        for name in selected:
            if name == "wave5":
                settings.update(PLAYWRIGHT_PATH=os.environ["PLAYWRIGHT_PATH"],
                                CHROMIUM_PATH=os.environ["CHROMIUM_PATH"])
                cmd = ["node22", scripts/"wave5_browser.cjs"]
            else:
                cmd = [sys.executable, "-B", scripts/(name+"_acceptance.py")]
            if name == "wave2":
                cmd.append(base)
            if name == "mvp":
                cmd += ["--base-url", base, "--username", "admin", "--normal-user", "visitor4"]
            result = sp.run(cmd, env=settings, input=(password+"\n"+password[:18]+"\n") if name=="mvp" else "",
                            text=True, capture_output=True, timeout=600)
            print(name, "exit", result.returncode, flush=True)
            print("successful checks", sum(line.startswith("OK ") for line in result.stdout.splitlines()), flush=True)
            for line in result.stdout.splitlines():
                if line.startswith(("SUMMARY ", "FAIL ")) and "@" not in line and "?" not in line:
                    print(line, flush=True)
            if result.returncode:
                failures.append(name)
                for line in result.stderr.splitlines():
                    if re.fullmatch(r'  File "[^"]+", line [0-9]+, in [\w<>]+',line):
                        print(line, flush=True)
                    elif line.startswith("AssertionError"):
                        print("assertion failed", flush=True)
                    elif line.startswith(("G2 failed:", "ModuleNotFoundError:", "FAIL ", "GET /", "POST /")) and "@" not in line and "?" not in line:
                        print(line[:90], flush=True)
        assert not failures, failures
        return
    if suite == "identity":
        calls = []
        answers = {
            "IdCardVerification": {"Result": "-1"},
            "DetectAuth": {"BizToken": "tc-face", "Url": "https://open.weixin.qq.com/fixture"},
            "GetDetectInfoEnhanced": {"Text": {"ErrCode": None}},
            "Id2MetaVerify": {"BizCode": "1"},
            "InitFaceVerify": {"CertifyId": "ali-face", "CertifyUrl": "https://face.example.test/fixture"},
            "DescribeFaceVerify": None,
        }
        class Vendor(http.server.BaseHTTPRequestHandler):
            def log_message(self, *args):
                pass
            def do_POST(self):
                action = self.headers.get("X-TC-Action") or self.headers["x-acs-action"]
                text = self.rfile.read(int(self.headers["Content-Length"])).decode()
                if self.path.startswith("/tc"):
                    form, obj = json.loads(text), {"Response": dict(answers[action], RequestId=f"tc-{len(calls)}")}
                else:
                    form = {k: v[0] for k, v in parse_qs(self.path.partition("?")[2]+"&"+text).items()}
                    assert self.headers["Authorization"].startswith("ACS3-HMAC-SHA256 Credential=ali-id,")
                    obj = {"Code": "424"} if answers[action] is None else {"Code": "200", "RequestId": action,
                                                                         "ResultObject": answers[action]}
                calls.append((action, form))
                self.send_response(200)
                self.end_headers()
                self.wfile.write(json.dumps(obj).encode())
        fake = stack.enter_context(http.server.ThreadingHTTPServer((HOST,0),Vendor))
        threading.Thread(target=fake.serve_forever,daemon=True).start()
        stack.callback(fake.shutdown)
        stop(left)
        vendor = f"http://{HOST}:{fake.server_port}"
        left = start(new, a, extra=dict(RUSTDNS_ORIGIN=f"http://{HOST}:{a}",
                     RUSTDNS_REALNAME_TENCENT_URL=vendor+"/tc", RUSTDNS_REALNAME_ALIYUN_URL=vendor+"/ali"))
        key = root/"data/secrets/realname.key"
        assert key.stat().st_mode & 0o777 == 0o600
        admin = request(a, "/prod-api/login", body=account)["token"]
        member = dict(username="member", password=password, email="member@example.test")
        request(a, "/prod-api/register", body=member)
        user = request(a, "/prod-api/login", body=member)["token"]
        base = "/prod-api/dnsr1/user-tenant/"
        tencent = dict(secretId="tc-id", secretKey="tc-key")
        aliyun = dict(accessKeyId="ali-id", accessKeySecret="ali-key")
        def save(provider, conf):
            request(a, base+"admin/realname-config", admin, dict(tenantId=0, providerCode=provider, enabled=1,
                    status="0", configRef=json.dumps(conf)))
        try:
            save("TENCENT_FACEID", tencent)
            raise RuntimeError("missing RuleId accepted")
        except AssertionError:
            pass
        save("TENCENT_ID2", tencent)
        save("TENCENT_FACEID", dict(tencent, ruleId="7"))
        save("ALIYUN_ID2", aliyun)
        save("ALIYUN_FACE", dict(aliyun, sceneId="9"))
        assert "tc-key" not in query("SELECT config_ref FROM dnsr1_realname_config")
        assert len(request(a, base+"context", user)["data"]["realnameConfigs"]) == 4
        rows = request(a, base+"admin/realname-config/list?tenantId=0", admin)["rows"]
        assert len(rows) == 4 and all(r["configRef"] == "********" for r in rows)
        card = "000000000000000000"
        def begin(provider, **more):
            obj = request(a, base+"realname/start", user, dict(providerCode=provider, realName="测试用户",
                          idCard=card, **more))["data"]
            assert card not in json.dumps(obj) and obj["providerCode"] == provider
            return obj
        def passed():
            return query("SELECT realname_status FROM dnsr1_user_profile p JOIN sys_user u USING(user_id) "
                         "WHERE u.user_name='member'") == "1"
        def again():
            assert passed()
            query("UPDATE dnsr1_user_profile SET realname_status=0; DELETE FROM rustdns_rate_limit")
        def check():
            return request(a, base+"realname/query", user, dict(verifyId=""))["data"]["status"]
        assert begin("TENCENT_ID2")["status"] == 2 and not passed()
        answers["IdCardVerification"]["Result"] = "0"
        assert begin("TENCENT_ID2")["status"] == 1
        again()
        face = begin("TENCENT_FACEID")
        assert face["authUrl"].startswith("https://open.weixin") and face["verifyId"] == "tc-face"
        assert calls[-1][1]["RuleId"] == "7" and calls[-1][1]["RedirectUrl"].endswith("/realname/return")
        assert check() == 0
        answers["GetDetectInfoEnhanced"]["Text"]["ErrCode"] = 0
        assert check() == 1
        again()
        assert begin("ALIYUN_ID2")["status"] == 1
        assert calls[-1][1]["UserName"] == "测试用户"
        again()
        assert begin("ALIYUN_FACE", meta='{"fixture":1}')["authUrl"].startswith("https://face.example")
        assert calls[-1][1]["SceneId"] == "9" and calls[-1][1]["MetaInfo"] == '{"fixture":1}'
        assert check() == 0
        answers["DescribeFaceVerify"] = {"Passed": "F", "SubCode": "204"}
        assert check() == 2 and not passed()
        text = key.read_text()
        stop(left)
        left = start(new, a)
        assert key.read_text() == text
        print("identity providers and generated key passed", flush=True)
        script = os.environ.get("FIXTURE_BROWSER_SCRIPT")
        if script:
            sp.run(["node22", script], check=True, env=dict(os.environ, G3_PORT=str(a), G3_PASSWORD=password))
        return
    if suite in ("dns", "dnsstop"):
        seen = threading.Event()
        writes = []
        records = []
        class DNS(http.server.BaseHTTPRequestHandler):
            def log_message(self, *args):
                pass
            def do_POST(self):
                form = parse_qs(self.rfile.read(int(self.headers["Content-Length"])).decode())
                obj = {"code": 0}
                if self.path == "/api/domain/7":
                    obj["data"] = dict(id="7", name="fixture.example.org")
                elif self.path == "/api/record/data/7":
                    obj.update(data=records, total=len(records))
                elif self.path == "/api/record/add/7":
                    writes.append("add")
                    records.append(dict(id="9", status="1", **{k: form[k][0] for k in ("name","value","type","line")}))
                    seen.set()
                    if suite == "dnsstop":
                        time.sleep(2)
                    # Upstream applied the write but disconnected before acknowledgement.
                    self.close_connection = True
                    return
                elif self.path == "/api/record/delete/7":
                    writes.append("delete")
                    records.clear()
                elif self.path in ("/api/record/update/7", "/api/record/status/7"):
                    writes.append(self.path.split("/")[3])
                else:
                    self.send_error(404)
                    return
                self.send_response(200)
                self.end_headers()
                self.wfile.write(json.dumps(obj).encode())
        fake = stack.enter_context(http.server.ThreadingHTTPServer((HOST,0),DNS))
        threading.Thread(target=fake.serve_forever,daemon=True).start()
        stack.callback(fake.shutdown)
        dns = fake.server_port
        stop(left)
        left = start(old, a, dns=dns)
        if suite == "dns":
            right = start(new, b, dns=dns)
        admin = request(a, "/prod-api/login", body=account)["token"]
        member = dict(username="member", password=password, email="member@example.test")
        peer_port = b if suite == "dns" else a
        request(peer_port, "/prod-api/register", body=member)
        user = request(peer_port, "/prod-api/login", body=member)["token"]
        base = "/prod-api/dnsr1/domain/"
        def create(path, body, who=admin):
            data = request(a, base+path, who, body)["data"]
            return data["id"] if isinstance(data,dict) else data
        did = create("admin/domains", dict(domainName="fixture.example.org", providerCode="local",
                     priceMode="FIXED", shared=True, status="0", aggregateDomainId="7"))
        pid = create("admin/plans", dict(domainId=did,planName="monthly",days=30,status="0"))
        query(f"UPDATE dnsr1_domain_plan SET renewal_points=0.25 WHERE id={pid}")
        rid = create("records",dict(domainId=did,planId=pid,hostRecord="www",recordType="A",
                     recordValue="192.0.2.1",recordLine="default",ttl=600),user)
        assert seen.wait(20)
        if suite == "dnsstop":
            right = start(new,b,dns=dns)
            assert query(f"SELECT status FROM dnsr1_dns_sync_task WHERE record_id={rid}") == "RUNNING"
        else:
            wait(lambda: query(f"SELECT status FROM dnsr1_dns_sync_task WHERE record_id={rid}") == "FAILED")
        stop(left)
        wait(lambda: query(f"SELECT aggregate_record_id FROM dnsr1_dns_record WHERE id={rid}") == "9")
        assert writes.count("add") == 1
        print("DNS lost response, peer adopted existing record, creates", writes.count("add"))
        if suite == "dnsstop":
            return
        left = start(old, a, dns=dns)
        def renew(p):
            try:
                request(p,base+f"records/{rid}/renew",user,dict(planId=pid,idempotencyKey="same-renewal"))
                return True
            except (AssertionError,OSError):
                return False
        with futures.ThreadPoolExecutor(2) as pool:
            assert sum(pool.map(renew,[a,b])) == 1
        assert query("SELECT COUNT(*) FROM dnsr1_point_ledger WHERE biz_type='DNS_RENEW'") == "1"
        assert query("SELECT balance FROM dnsr1_point_account JOIN sys_user USING(user_id) WHERE user_name='member'") == "0.7500"
        wait(lambda: "update" in writes)
        wait(lambda: query(f"SELECT COUNT(*) FROM dnsr1_dns_sync_task WHERE record_id={rid} AND status='SUCCESS'") == "2")
        print("renewals 1, ledger entries 1, balance 0.7500")
        query(f"UPDATE dnsr1_dns_record SET expire_time=UTC_TIMESTAMP()-INTERVAL 1 DAY WHERE id={rid}")
        stop(right)
        right = start(new,b,dns=dns)
        wait(lambda: query(f"SELECT del_flag FROM dnsr1_dns_record WHERE id={rid}") == "2")
        assert query(f"SELECT COUNT(*) FROM dnsr1_dns_operation_log WHERE record_id={rid} AND operation='EXPIRE_DELETE_QUEUED'") == "1"
        assert writes.count("delete") == writes.count("add") == 1
        print("expiry queued once, upstream writes", writes)
        return
    opts = dict(enabled=1, smtpHost=HOST, smtpPort=smtp.server_address[1],
                username="robot@example.test", sslEnabled=0, tlsEnabled=0,
                registerEmailCodeEnabled=1, notifyAdminOnError=1, adminNotifyEmails="ops@example.test")
    for key, value in opts.items():
        query(f"INSERT INTO dnsr1_system_config(config_key,config_value) VALUES('mail.{key}','{value}') "
              "ON DUPLICATE KEY UPDATE config_value=VALUES(config_value)")
    def login(p):
        return request(p, "/prod-api/login", body=account)["token"]
    if suite in ("oldmail","direct","live"):
        stop(left)
        left = start(old, a)
        hold.set()
        query("INSERT INTO rustdns_mail_outbox(event_key,tenant_id,user_id,target,kind,subject_ref) "
              "VALUES('shutdown',0,1,'ADMIN','ERROR','old')")
        assert accepted.wait(25), query("SELECT status,attempts FROM rustdns_mail_outbox WHERE kind='ERROR'")
        began = time.monotonic()
        if suite != "direct":
            right = start(new,b)
        if suite == "live":
            wait(lambda: query("SELECT status FROM rustdns_mail_outbox WHERE event_key='shutdown'") == "SENT")
            time.sleep(16)
            assert inbox.qsize() == 1
            assert query("SELECT attempts FROM rustdns_mail_outbox WHERE event_key='shutdown'") == "1"
            print("live SMTP, one attempt, one DATA after peer poll")
            return
        stop(left)
        if suite == "direct":
            right = start(new,b)
        hold.clear()
        state = "SELECT status,attempts FROM rustdns_mail_outbox WHERE event_key='shutdown'"
        print("old mail exit",query(state),flush=True)
        assert inbox.qsize() == 1
        if query(state).startswith("RUNNING"):
            assert int(query("SELECT TIMESTAMPDIFF(SECOND,UTC_TIMESTAMP(),due_at) FROM rustdns_mail_outbox WHERE event_key='shutdown'")) > 0
            wait(lambda: query(state).startswith("SENT"),115)
            elapsed = time.monotonic() - began
            assert elapsed >= 88
            print("lease recovery seconds", round(elapsed,2))
        print("mail after lease", query(state), "SMTP DATA count", inbox.qsize(),flush=True)
        return
    token = login(a)
    right = start(new, b)
    info = "/prod-api/getInfo"
    request(b, info, token)
    other = login(b)
    request(a, info, other)
    address = "member@example.test"
    request(a, "/prod-api/register/emailCode", body={"email": address})
    code = re.search(rb"(?<!\d)\d{6}(?!\d)", inbox.get(timeout=10).get_payload(decode=True))[0].decode()
    request(b, "/prod-api/register", body=dict(username="member", password=password,
                                              email=address, emailCode=code))
    print("bidirectional sessions and registration passed")
    query("INSERT INTO rustdns_job(job_name,job_group,invoke_target,cron_expression,status) "
          "VALUES('test','test','captcha.purgeExpired','* * * * * ?','0')")
    conf = root/"nginx.conf"
    lua = os.environ.get("FIXTURE_LUA_PATH")
    lua_path = f'lua_package_path "{lua}/?.lua;{lua}/?/init.lua;;";' if lua else ""
    def route(p):
        conf.write_text(f"""worker_processes 1;
pid {root}/nginx.pid;
error_log stderr;
events {{ worker_connections 128; }}
http {{ {lua_path} access_log off; client_body_temp_path {root}/body; proxy_temp_path {root}/proxy;
fastcgi_temp_path {root}/fcgi; uwsgi_temp_path {root}/uwsgi; scgi_temp_path {root}/scgi;
server {{ listen {HOST}:{front}; location / {{
proxy_request_buffering off; proxy_http_version 1.1;
proxy_pass http://{HOST}:{p}; add_header X-Slot {p} always;
}} }} }}""")
    route(a)
    (root/"logs").mkdir()
    proxy = sp.Popen([nginx, "-e", "stderr", "-p", str(root)+"/", "-c", str(conf), "-g", "daemon off;"], env=env,stderr=sp.PIPE)
    stack.callback(stop,proxy)
    def active(p):
        if proxy.poll() is not None:
            print(proxy.stderr.read().decode()[:500])
            raise RuntimeError("nginx failed to start")
        with contextlib.closing(http.client.HTTPConnection(HOST, front, timeout=3)) as c:
            c.request("GET", "/ready")
            res = c.getresponse()
            res.read()
            return res.status == 200 and res.getheader("X-Slot") == str(p)
    try:
        wait(lambda: active(a),8)
    except TimeoutError:
        stop(proxy)
        print(proxy.stderr.read().decode()[:500])
        raise
    def switch(p):
        route(p)
        proxy.send_signal(signal.SIGHUP)
        wait(lambda: active(p), 10)
    running = threading.Event()
    running.set()
    def load():
        count = 0
        while running.is_set():
            request(front, info, other)
            count += 1
            time.sleep(.04)
        return count
    with futures.ThreadPoolExecutor(4) as pool, futures.ThreadPoolExecutor(1) as pool_with_signal:
        jobs = [pool.submit(load) for _ in range(4)]
        try:
            with contextlib.closing(http.client.HTTPConnection(HOST, front, timeout=15)) as c:
                head = b'--test\r\nContent-Disposition: form-data; name="file"; filename="a.png"\r\n\r\n'
                image = b"\x89PNG\r\n\x1a\n" + os.urandom(65536)
                tail = b"\r\n--test--\r\n"
                c.putrequest("POST", "/prod-api/common/upload")
                c.putheader("Authorization", "Bearer "+other)
                c.putheader("Content-Type", "multipart/form-data; boundary=test")
                c.putheader("Content-Length", str(len(head+image+tail)))
                c.endheaders(head+image[:1024])
                time.sleep(.5)
                switch(b)
                time.sleep(5)
                drain = pool_with_signal.submit(stop,left)
                time.sleep(.25)
                c.send(image[1024:]+tail)
                res = c.getresponse()
                assert res.getheader("X-Slot") == str(a)
                path = json.loads(res.read())["fileName"]
                assert request(front, path) == image
            drain.result()
            print("in-flight upload completed across reload and SIGTERM")
            left = start(old, a)
            request(a, info, other)
            switch(a)
            request(front, info, other)
        finally:
            running.clear()
        print("successful requests", sum(j.result() for j in jobs))
    count, distinct = map(int, query("SELECT COUNT(*),COUNT(DISTINCT start_time) FROM rustdns_job_log WHERE status='0'").split())
    assert count == distinct and count >= 2
    print("scheduler unique ticks", count)
    query("INSERT INTO rustdns_mail_outbox(event_key,tenant_id,user_id,target,kind,subject_ref) "
          "VALUES('shared',0,1,'ADMIN','ERROR','shared')")
    wait(lambda: query("SELECT status FROM rustdns_mail_outbox WHERE event_key='shared'") == "SENT")
    assert query("SELECT attempts FROM rustdns_mail_outbox WHERE event_key='shared'") == "1"
    assert inbox.qsize() == 1
    inbox.get_nowait()
    print("shared SMTP job delivered once")
    # Force the new worker to own the SMTP request, then bring back the peer.
    switch(b)
    stop(left)
    hold.set()
    query("INSERT INTO rustdns_mail_outbox(event_key,tenant_id,user_id,target,kind,subject_ref) "
          "VALUES('test',0,1,'ADMIN','ERROR','test')")
    assert accepted.wait(25), query("SELECT status,attempts FROM rustdns_mail_outbox WHERE kind='ERROR'")
    stop(right)
    left = start(old, a)
    switch(a)
    # Both slots were down here, so for a few milliseconds the retiring nginx
    # worker may still answer for the stopped slot. Overlap is covered above.
    wait(lambda: request(front, info, other))
    assert query("SELECT status,attempts FROM rustdns_mail_outbox WHERE event_key='test'") == "SENT\t1"
    assert inbox.qsize() == 1
    print("SMTP drain passed")
    stop(left)
    query("CREATE TABLE future_feature(id INT); INSERT INTO rustdns_schema_migration(version,checksum,state,started_at) "
          "VALUES(14,UNHEX(SHA2('future',256)),'applied',UTC_TIMESTAMP(6))")
    right = start(new, b)
    stop(right)
    query("UPDATE rustdns_schema_migration SET checksum=UNHEX(SHA2('changed',256)) WHERE version=1")
    start(new, b, reject=True)
    print("known checksum rejected")


if __name__ == "__main__":
    assert __debug__ and re.fullmatch(r"/tmp/claude-build\.[A-Za-z0-9]{8}", str(Path.cwd()))
    with tempfile.TemporaryDirectory(dir=Path.cwd()) as temp, contextlib.ExitStack() as cleanup:
        run(Path(temp), cleanup, *(Path(v).resolve(strict=True) for v in sys.argv[1:]))
