#!/usr/bin/env python3
"""Use only with an isolated, disposable local G3 database and test users.
Enable registration and disable captcha in the fixture. Requires cryptography.
Never run against real merchants. The script replaces the fixture gateway keys.
"""
import base64
import concurrent.futures
import hashlib
import http.client
import json
import os
import secrets
import time
from decimal import Decimal
from urllib.parse import urlencode, urlsplit, parse_qsl

from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import padding, rsa


def request(path, token=None, body=None, method=None, form=False):
    conn = http.client.HTTPConnection('127.0.0.1', int(os.environ['G3_PORT']), timeout=20)
    headers = {'Content-Type': 'application/x-www-form-urlencoded' if form else 'application/json'}
    if token:
        headers['Authorization'] = 'Bearer ' + token
    data = None if body is None else (urlencode(body) if form else json.dumps(body))
    conn.request(method or ('POST' if data else 'GET'), '/prod-api/' + path, data, headers)
    res = conn.getresponse()
    content = res.read().decode()
    conn.close()
    if form:
        return res.status, content, res.getheader('Location')
    obj = json.loads(content)
    assert obj.get('code') != 500, (path, 'internal error')
    return obj


def api(*args, **kwargs):
    r = request(*args, **kwargs)
    assert r.get('code') == 200, (args[0], r.get('code'), r.get('msg'))
    return r


def race(f, n=8):
    with concurrent.futures.ThreadPoolExecutor(n) as pool:
        return list(pool.map(f, range(n)))


def canonical(params):
    return '&'.join(f'{k}={v}' for k, v in sorted(params.items())
                    if v and k not in ('sign', 'sign_type')).encode()


def main():
    admin = api('login', body=dict(username='admin', password=os.environ['G3_PASSWORD']))['token']
    def register():
        name = 'g' + secrets.token_hex(5)
        credentials = dict(username=name, password='G!1' + secrets.token_hex(6), email=name+'@example.test')
        api('register', body=credentials)
        return api('login', body=credentials)['token']
    user, peer = register(), register()
    root = 'dnsr1/'
    def balance(token=user):
        return api(root+'points/balance', token)['data']
    def amount():
        return Decimal(str(balance()['balance']))
    assert amount() == 1
    uid = balance()['userId']
    adjust = root+'points/admin/adjust'
    charge = dict(userId=uid, direction=2, points='0.7501', reason='G3 debit')
    assert request(adjust,user,charge)['code'] == 403
    assert request(adjust,admin,dict(charge,points='0.00001'))['code'] != 200
    assert race(lambda i: request(adjust,admin,dict(charge,idempotencyKey=secrets.token_hex(8)))['code']).count(200)==1
    assert amount()==Decimal('0.2499')
    credit = dict(charge,direction=1,idempotencyKey=secrets.token_hex(8))
    assert race(lambda i:request(adjust,admin,credit)['code']).count(200)==1
    assert amount()==1
    ex = root+'exchange/'
    api(ex+'admin/settings',admin,{'enabled':True},'PUT')
    code = api(ex+'admin/codes/generate',admin,dict(count=1,points='2.3456',ownerUserId=uid))['data'][0]['codeValue']
    assert request(ex+'redeem',peer,{'code':code})['code']!=200
    assert race(lambda i:request(ex+'redeem',user,{'code':code})['code']).count(200)==1
    assert amount()==Decimal('3.3456')
    print('ledger, precision, overdraft, single redemption OK', flush=True)
    pay = root+'payment/'
    cfg = root+'system-config/admin/config'
    secret = secrets.token_hex(32)
    settings = {'epay.enabled':'1','epay.pid':'1234','epay.mode':'V1','epay.v1Key':secret,
                'epay.apiUrl':'https://example.test','epay.feeRatePercent':'1.00',
                'epay.notifyUrl':'https://example.test/prod-api/dnsr1/payment/notify/epay',
                'epay.returnUrl':'https://example.test/prod-api/dnsr1/payment/return/epay'}
    assert request(cfg,user,settings,'PUT')['code']==403
    assert secret not in str(api(cfg,admin,settings,'PUT'))
    assert secret not in str(api(cfg,admin))
    title = 'G3'+secrets.token_hex(4)
    assert request(pay+'admin/packages',admin,dict(packageName=title,amount='10.00',points='-1',packageType='PAYMENT_TEST'))['code']!=200
    api(pay+'admin/packages',admin,dict(packageName=title,amount='10.00',points='8.1234'))
    pkg = next(p['id'] for p in api(pay+'packages',user)['data'] if p['packageName']==title)
    def order():
        r=api(pay+'orders',user,dict(packageId=pkg,paymentType='alipay'))['data']
        assert request(pay+'orders/'+r['orderNo'],peer)['code']!=200
        return dict(parse_qsl(urlsplit(r['payUrl']).query))
    def fields(q):
        return dict(pid='1234',money=q['money'],type='alipay',out_trade_no=q['out_trade_no'],
                    trade_status='TRADE_SUCCESS',trade_no='G3'+secrets.token_hex(10))
    def signed(p,key=None):
        msg=canonical(p)
        if key:
            sig=base64.b64encode(key.sign(msg,padding.PKCS1v15(),hashes.SHA256())).decode()
        else:
            sig=hashlib.md5(msg+secret.encode()).hexdigest()
        return dict(p,sign=sig,sign_type='RSA' if key else 'MD5')
    def callback(p,browser=False,get=False):
        path=pay+('return' if browser else 'notify')+'/epay'
        status,body,loc=request(path+('?'+urlencode(p) if get else ''),body=None if get else p,form=True)
        if browser:
            assert status==302 and loc.startswith('/payment/return?') and 'sign=' not in loc
            return dict(parse_qsl(urlsplit(loc).query))['status']
        assert status==200 and body in ('success','fail')
        return body
    q=order()
    assert q['sign'].lower()==signed(q)['sign'] and Decimal(q['money'])==Decimal('9.90')
    p=fields(q)
    for k,v in [('money','10'),('money','10.101'),('pid','bad'),('trade_status','WAIT'),('currency','USD'),('type','wxpay')]:
        assert callback(signed(dict(p,**{k:v})))=='fail', k
    waiting=dict(p,trade_status='WAIT')
    del waiting['trade_no']
    assert callback(signed(waiting))=='fail'
    assert callback(dict(signed(p),sign='bad'))=='fail'
    assert amount()==Decimal('3.3456')
    supplement=pay+'admin/orders/'+p['out_trade_no']+'/supplement'
    def settle(i):
        if i%3==0:
            return api(supplement,admin,dict(reason='G3',gatewayTradeNo=p['trade_no']))['data']['success']
        return callback(signed(p),i%3==1,i%2==1)=='success'
    assert all(race(settle,12))
    compat=dict(p,trade_status='trade_finished',money=p['money']+'00')
    del compat['type']
    assert callback(signed(compat))=='success'
    assert amount()==Decimal('11.4690')
    assert callback(signed(dict(fields(order()),trade_no=p['trade_no'])))=='fail'
    print('V1, notify/return/supplement, cross-order replay OK',flush=True)
    merchant,platform=[rsa.generate_private_key(public_exponent=65537,key_size=2048) for _ in range(2)]
    pem=serialization.Encoding.PEM
    api(cfg,admin,{'epay.mode':'V2','epay.v2ApiUrl':'https://example.test/api/pay/submit',
        'epay.v2MerchantPrivateKey':merchant.private_bytes(pem,serialization.PrivateFormat.PKCS8,serialization.NoEncryption()).decode(),
        'epay.v2PlatformPublicKey':platform.public_key().public_bytes(pem,serialization.PublicFormat.SubjectPublicKeyInfo).decode()},'PUT')
    q=order()
    merchant.public_key().verify(base64.b64decode(q['sign']),canonical(q),padding.PKCS1v15(),hashes.SHA256())
    p=dict(fields(q),timestamp=str(int(time.time())))
    assert callback(signed(p,merchant))=='fail'
    assert callback(signed(dict(p,timestamp=str(int(time.time())-400)),platform))=='fail'
    assert callback(signed(p,platform))=='success'
    assert amount()==Decimal('19.5924')
    rows=api(root+'points/ledger/list',user)['rows']
    assert len(rows)==6 and sum(r['bizType']=='RECHARGE' for r in rows)==2
    print('V2 merchant/platform separation, timestamp, ledger OK',flush=True)
    identity=root+'user-tenant/'
    api(identity+'admin/realname-config',admin,dict(tenantId=0,providerCode='MANUAL',enabled=1,status='0'))
    assert api(identity+'context',user)['data']['realnameConfigs']
    card='000000000000000000'
    r=api(identity+'realname/start',user,dict(providerCode='MANUAL',realName='测试用户',idCard=card))
    assert card not in str(r) and '测试用户' not in str(r)
    assert card not in str(api(identity+'realname/latest',user))
    assert r['data']['status']==0
    print('identity masking OK; G3 user',uid,flush=True)


if __name__ == '__main__':
    main()
