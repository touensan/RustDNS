#!/usr/bin/env python3
"""Gate G1 smoke checks. Use disposable test accounts and a trusted origin."""
import argparse
import getpass
import json
import re
from urllib.error import HTTPError, URLError
from urllib.parse import urlsplit
from urllib.request import build_opener, HTTPRedirectHandler, Request

FLAGS = set("""commercialLicense redisCache pagesHosting domainRegistration
localAiDetection aiAssistant rainyunRewards codeGenerator integrationTest
legacyUpdater proRiskSaas proCdnSaas""".split())
BLOCKED = re.compile(
    r"commercial[-_]?license|(?:^|/)license(?:/|$)|redis|monitor/cache|pages|hosting-admin|"
    r"registration|domain-register|ai-detection|(?:^|/)ai(?:/|$)|aiAssistant|risk|manual-?traffic|"
    r"rainyun|talent|tool/gen|GenEdit|druid|swagger|integration-?test|legacy-?updater|version/update", re.I)
EXCLUDED = ("/dnsr1/pages/me", "/dnsr1/risk/admin/tasks/list", "/dnsr1/account-risk/status",
            "/monitor/cache", "/dnsr1/commercial-license/status", "/dnsr1/version/update/status")
ADMIN = ("/dnsr1/domain/admin/domains/list", "/dnsr1/domain/admin/records/list")
BLACKLIST = "/system/config/configKey/sys.login.blackIPList"
# Case-sensitive Vue module paths shipped by the Wave 1 UI.
LEAF_COMPONENTS = set("""
InnerLink index system/user/index system/role/index system/menu/index system/dept/index
system/post/index system/dict/index system/dict/data system/config/index
system/notice/index system/user/profile/index monitor/online/index monitor/operlog/index
monitor/logininfor/index monitor/server/index monitor/job/index monitor/job/log
dnsr1/domain/index dnsr1/domain/recordType dnsr1/domain/plan dnsr1/domain/record
dnsr1/domain/tag dnsr1/member/user dnsr1/member/group dnsr1/config/site
dnsr1/config/version dnsr1/message/index dnsr1/center/index dnsr1/center/exchange
dnsr1/profile/index dnsr1/exchange/index dnsr1/simple/index dnsr1/points/ledger
dnsr1/payment/order dnsr1/payment/package dnsr1/payment/return dnsr1/realname/config
dnsr1/withdrawal/index dnsr1/commission/index dnsr1/proxy/node dnsr1/proxy/site
dnsr1/proxy/log dnsr1/seo/index dnsr1/saas/index
""".split())
RECORDS = "/dnsr1/domain/records/list"


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


class NoRedirect(HTTPRedirectHandler):
    def redirect_request(self, *args):
        return None


class Client:
    def __init__(self, base):
        self.base = base.rstrip("/")
        self.http = build_opener(NoRedirect)
        self.token = None

    def request(self, path, body=None, status=200, code=200, html=False):
        url = self.base + ("" if html or path == "/ready" else "/prod-api") + path
        headers = {"Accept": "text/html" if html else "application/json"}
        if self.token:
            headers["Authorization"] = "Bearer " + self.token
        if body is not None:
            headers["Content-Type"] = "application/json"
        req = Request(url, None if body is None else json.dumps(body).encode(), headers)
        try:
            response = self.http.open(req, timeout=15)
        except HTTPError as error:
            response = error
        with response:
            mime = response.headers.get_content_type()
            raw = response.read()
            require(response.status in (status if isinstance(status, tuple) else (status,)),
                    f"{path} HTTP {response.status}")
            if html:
                require(mime == "text/html" and b"<html" in raw.lower(), "missing SPA HTML")
                return
            require(mime == "application/json", f"{path} expected JSON")
            obj = json.loads(raw)
            require(isinstance(obj, dict), f"{path} expected object")
            if response.status >= 400 or ("code" in obj and obj["code"] != 200):
                require(response.headers.get_all("Content-Type") == ["application/json"],
                        f"{path} expected exact application/json on error")
            if code is not None:
                require(obj.get("code") == code, f"{path} expected business code {code}")
            print(f"OK {path} HTTP {response.status}")
            return obj


def features(obj):
    require(isinstance(obj, dict) and set(obj) == FLAGS and all(v is False for v in obj.values()),
            "expected all 12 feature flags disabled")


def routes(items):
    require(isinstance(items, list), "invalid router tree")
    for row in items:
        require(isinstance(row, dict), "invalid route")
        for key in ("path", "name", "component", "redirect"):
            require(not BLOCKED.search(str(row.get(key, ""))), f"excluded route in {key}")
        children = row.get("children")
        if children is None or children == []:
            component = row.get("component")
            require(isinstance(component, str) and component in LEAF_COMPONENTS,
                    f"invalid leaf component {component!r}")
        else:
            routes(children)


def session(client, username, password, uuid, code, normal=False):
    captcha = client.request("/captchaImage")
    if not normal:
        portal = client.request("/dnsr1/public/portal")
        features((portal.get("data") or {}).get("features"))
    if not uuid and captcha.get("captchaEnabled", True):
        uuid = captcha.get("uuid")
        code = code or captcha.get("testCode")
        require(uuid and code, "captcha required, supply a fresh --uuid and --code for this account")
    login = client.request("/login", dict(username=username, password=password, uuid=uuid or "", code=code or ""))
    client.token = login.get("token")
    require(isinstance(client.token, str) and client.token.strip(), "missing token")
    try:
        info = client.request("/getInfo")
        user = info.get("user")
        require(isinstance(user, dict) and user and not any("password" in k.lower() for k in user),
                "missing user or leaked password field")
        require(all(isinstance(info.get(k), list) for k in ("roles", "permissions")), "missing RBAC arrays")
        features(info.get("features"))
        routes(client.request("/getRouters").get("data"))
        if normal:
            client.request(BLACKLIST, status=(200, 403), code=403)
        for path in ADMIN:
            if normal:
                client.request(path, status=(200, 403), code=403)
            else:
                require(isinstance(client.request(path).get("rows"), list), path + " missing rows")
        require(isinstance(client.request(RECORDS).get("rows"), list), "missing records")
        if not normal:
            client.request("/dnsr1/version/overview")
        for path in EXCLUDED:
            result = client.request(path, status=(200, 400, 403, 404, 405), code=None)
            require(type(result.get("code")) is int and result["code"] != 200, path + " still enabled")
    finally:
        client.request("/logout", {})
    client.request("/getInfo", code=401)
    client.token = None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base-url", required=True)
    parser.add_argument("--username", required=True)
    parser.add_argument("--password", help="omit for a private prompt")
    for key in ("normal-user", "normal-pass", "uuid", "code", "normal-uuid", "normal-code"):
        parser.add_argument("--" + key)
    args = parser.parse_args()
    url = urlsplit(args.base_url)
    if url.scheme not in ("http", "https") or not url.hostname or url.username or url.query or url.fragment:
        parser.error("invalid base URL")
    if args.normal_pass and not args.normal_user:
        parser.error("--normal-pass requires --normal-user")
    client = Client(args.base_url)
    ready = client.request("/ready", code=None)
    ready = ready.get("data") or ready
    require(ready.get("dbOk") is True and ready.get("installed") is True, "not ready")
    session(client, args.username, args.password or getpass.getpass(), args.uuid, args.code)
    if args.normal_user:
        session(client, args.normal_user, args.normal_pass or getpass.getpass(),
                args.normal_uuid, args.normal_code, True)
    client.request("/nonexistent", status=404, code=404)
    client.request("/account/console", html=True)
    print("G1 HTTP checks passed")


if __name__ == "__main__":
    try:
        main()
    except (RuntimeError, URLError, ValueError, TimeoutError) as error:
        raise SystemExit(str(error) if isinstance(error, RuntimeError) else type(error).__name__)
