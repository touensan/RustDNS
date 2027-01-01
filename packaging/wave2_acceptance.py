#!/usr/bin/env python3
"""Gate G2. Run only on an isolated fixture with local DNS and A enabled.

Supply distinct admin/user/peer session JWTs in G2_ADMIN, G2_USER and G2_PEER.
Use same-tenant accounts with free plans, record quota.
Example: python3 packaging/wave2_acceptance.py http://127.0.0.1:8080
"""
import argparse
from contextlib import ExitStack
import hashlib
import json
import os
import secrets
from urllib.error import HTTPError
from urllib.parse import urlsplit
from urllib.request import build_opener, HTTPRedirectHandler, Request

ADMIN = "/prod-api/dnsr1/domain/admin"
RECORDS = "/prod-api/dnsr1/domain/records"
KEYS = "/prod-api/dnsr1/api-keys"
OPEN = "/open-api/v1/records"
LEGACY = "/api/domain_name/api/domain_name/"


class GateError(Exception):
    pass


def check(ok, message):
    if not ok:
        raise GateError(message)


class NoRedirect(HTTPRedirectHandler):
    def redirect_request(self, *args):
        return None


class Client:
    def __init__(self, base, **headers):
        self.base = base
        self.headers = headers
        self.http = build_opener(NoRedirect)

    def call(self, method, path, body=None, codes=(200,), status=None):
        label = f"{method} {path.split('?')[0]}"
        req = Request(self.base + path, method=method, headers={
            "Content-Type": "application/json", "Accept": "application/json", **self.headers,
        }, data=None if body is None else json.dumps(body).encode())
        try:
            response = self.http.open(req, timeout=30)
        except HTTPError as exc:
            response = exc
        with response:
            check(response.headers.get_content_type() == "application/json", label + " expected JSON")
            obj = json.load(response)
            check(isinstance(obj, dict), label + " invalid response")
            code = obj.get("code")
            check(code in codes and response.status in (200, code)
                  and (status is None or response.status == status),
                  f"{label} HTTP {response.status}, expected codes {codes}")
        print("OK", label)
        return obj


def identifier(response):
    value = response["data"]
    if isinstance(value, dict):
        value = value.get("id", value.get("recordId"))
    check(type(value) is int and value > 0, "missing created ID")
    return value


def rows(response):
    data = response.get("data", response)
    result = data if isinstance(data, list) else data.get("rows")
    check(isinstance(result, list), "missing rows")
    return result


def tracked(stack, client, path, item_id):
    """Delete only an ID returned by this run, even on an assertion failure."""
    pending = True

    def remove():
        nonlocal pending
        if pending:
            client.call("DELETE", f"{path}/{item_id}")
            pending = False

    stack.callback(remove)
    return remove


def catalog(stack, admin, path, body, field):
    item_id = identifier(admin.call("POST", path, body))
    tracked(stack, admin, path, item_id)
    changed = dict(body, id=item_id, sortOrder=17)
    if field != "domainName":
        changed[field] += "2"
    admin.call("PUT", path, changed)
    result = rows(admin.call("GET", path + "/list?pageSize=200"))
    check(any(r["id"] == item_id and r[field] == changed[field] and r["sortOrder"] == 17
              for r in result), "catalog update not visible " + path)
    return item_id


def lifecycle(stack, client, path, body, peer=None):
    rid = identifier(client.call("POST", path, body))
    remove = tracked(stack, client, path, rid)
    target = f"{path}/{rid}"
    record = client.call("GET", target)["data"]
    check(record["hostRecord" if peer else "name"] == body["hostRecord"], "incorrect record")
    updated = dict(body, id=rid, recordValue="192.0.2.2")
    if peer:
        peer.call("GET", target, codes=(403, 404))
        peer.call("PUT", target, updated, (403, 404))
        check(all(r["id"] != rid for r in rows(peer.call("GET", path + "/list?pageSize=200"))),
              "cross-user list leaked a record")
    client.call("PUT", target, updated)
    check(client.call("GET", target)["data"]["recordValue" if peer else "value"] == updated["recordValue"],
          "record update missing")
    client.call("POST", target + "/renew", {"planId": body["planId"]})
    renewed = client.call("GET", target)["data"]
    expiry = "expireTime" if peer else "expireDate"
    check(renewed[expiry] > record[expiry], "renewal did not extend expiry")
    if peer:
        for action, expected in (("pause", 1), ("resume", 0)):
            client.call("POST", target + "/" + action, {"reason": "G2"})
            check(client.call("GET", target)["data"]["status"] == expected, "wrong record status")
    return rid, remove


def key_checks(stack, user, anon, name, body):
    params = dict(name=name, scopes=["dnsRead"], domainIds=[body["domainId"]])
    created = user.call("POST", KEYS, params)["data"]
    kid = created["key"]["id"]
    revoke = tracked(stack, user, KEYS, kid)
    token = created["token"]
    check(token.startswith("dnsr1_") and len(token) > 12, "invalid key format")
    listing = user.call("GET", KEYS)
    encoded = json.dumps(listing)
    check(token not in encoded and hashlib.sha256(token.encode()).hexdigest() not in encoded
          and all(not any("hash" in k.lower() or "token" in k.lower() for k in r)
                  for r in rows(listing)), "key list exposed sensitive material")
    check(any(r["id"] == kid for r in rows(listing)), "created key missing")
    api = Client(anon.base, **{"X-API-Key": token})
    anon.call("GET", OPEN, codes=(401,))
    api.call("GET", OPEN)
    api.call("POST", OPEN, body, (403,))
    user.call("PUT", f"{KEYS}/{kid}", dict(params, name=name + "2",
              scopes=["dnsRead", "create", "resolve", "renew", "delete"]))
    rid, remove = lifecycle(stack, api, OPEN, body)
    check("A" in anon.call("GET", LEGACY + "typelist")["data"], "anonymous type list missing A")
    listing = LEGACY + "getdnsrecordlist"
    anon.call("POST", listing, {}, (401,))
    records = rows(anon.call("POST", listing, {"token": token}))
    check(any(r["id"] == rid for r in records), "legacy list missing API record")
    user.call("POST", f"{RECORDS}/{rid}/pause", {"reason": "G2"})
    reasons = anon.call("POST", LEGACY + "prohibitionreasons", {"token": token, "id": rid})
    check(reasons["data"]["reason"].strip(), "missing prohibition reason")
    user.call("POST", f"{RECORDS}/{rid}/resume", {})
    remove()
    revoke()
    api.call("GET", OPEN, codes=(401,))
    anon.call("POST", listing, {"token": token}, (401,))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base")
    args = parser.parse_args()
    base = args.base.rstrip("/")
    url = urlsplit(base)
    check(url.hostname and not (url.username or url.password or url.path or url.query or url.fragment)
          and (url.scheme == "https" or (url.scheme == "http" and url.hostname in
               ("localhost", "127.0.0.1", "::1"))), "expected HTTPS or loopback HTTP origin")
    tokens = [os.getenv("G2_" + role) for role in ("ADMIN", "USER", "PEER")]
    check(all(tokens) and len(set(tokens)) == 3, "set distinct G2_ADMIN, G2_USER and G2_PEER")
    admin, user, peer = [Client(base, Authorization="Bearer " + token) for token in tokens]
    anon = Client(base)
    for method in ("GET", "POST"):
        admin.call(method, ADMIN + "/records/1/manual-policy", codes=(404,), status=404)
    admin.call("PUT", ADMIN + "/records/1/review-enabled", {}, (404,), status=404)
    name = "g2" + secrets.token_hex(4)
    domain = name + ".example.org"
    with ExitStack() as stack:
        catalog(stack, admin, ADMIN + "/domain-tags",
                dict(tagCode=name, tagName=name, tagType="domain"), "tagName")
        catalog(stack, admin, ADMIN + "/record-types",
                dict(typeCode=name.upper(), typeName=name), "typeName")
        did = catalog(stack, admin, ADMIN + "/domains",
                      dict(domainName=domain, providerCode="local", priceMode="FIXED",
                           shared=True, blockedPrefixes="blocked", status="0"), "domainName")
        pid = catalog(stack, admin, ADMIN + "/plans",
                      dict(domainId=did, planName=name, days=30, status="0"), "planName")
        public = anon.call("GET", "/prod-api/dnsr1/public/domains?keyword=" + name)
        check(any(r["domainName"] == domain for r in rows(public)), "domain not public")
        body = dict(domainId=did, planId=pid, hostRecord="www", recordType="A",
                    recordValue="192.0.2.1", recordLine="default", ttl=600)
        user.call("POST", RECORDS, dict(body, hostRecord="blocked"), (400, 403, 601))
        rid, remove = lifecycle(stack, user, RECORDS, body, peer)
        user.call("PUT", f"{RECORDS}/{rid}/ssl", {}, (404,), status=404)
        for action in ("ssl", "risk-detection"):
            admin.call("PUT", f"{ADMIN}/records/{rid}/{action}", {}, (404,), status=404)
        remove()
        key_checks(stack, user, anon, name, dict(body, hostRecord="api"))
    print("G2 passed")


if __name__ == "__main__":
    try:
        main()
    except GateError as error:
        raise SystemExit(str(error)) from None
    except Exception as error:
        # Never echo request headers, response bodies, or server error strings.
        raise SystemExit("G2 failed: " + type(error).__name__) from None
