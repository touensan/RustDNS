"""Loopback-only acceptance for a disposable MySQL fixture with captcha off."""
import os
import secrets

from wave3_acceptance import api, request


def main():
    admin = api('login', body=dict(username='admin', password=os.environ['G3_PASSWORD']))['token']
    root = 'dnsr1/user-tenant/'
    manage = root + 'admin/'
    groups = manage + 'member-groups'
    profiles = manage + 'profiles'
    assign = manage + 'user-members/assign'
    suffix = secrets.token_hex(5)
    account = dict(userName='p' + suffix, password='P!1' + secrets.token_hex(6),
                   email=suffix + '@example.test')
    group = dict(groupName='G' + suffix, defaultFlag=0, requireRealName=0, discountRate=0.85)
    api(groups, admin, group)
    group = api(groups + '/list?groupName=' + group['groupName'], admin)['rows'][0]
    gid = group['id']
    api(groups, admin, dict(group, groupName='H' + suffix), 'PUT')
    assert request(profiles + '/quick-create', admin, dict(account, groupId=-1))['code'] != 200
    user = api(profiles + '/quick-create', admin, dict(account, groupId=gid))['data']
    uid = user['userId']
    assert user['memberGroupId'] == gid
    login = dict(username=account['userName'], password=account['password'])
    token = api('login', body=login)['token']
    caps = root + 'substation/capabilities'
    assert not api(caps, token)['data']['platformAdmin']
    assert api(caps + '/canViewOrders/check', token)['data']['allowed']
    assert request(caps + '/unknown/check', token)['code'] == 403
    assert request(assign, token, dict(userId=uid, groupId=1))['code'] == 403
    assert request(groups + '/' + str(gid), admin, method='DELETE')['code'] != 200
    assert request(profiles + '/1', admin, method='DELETE')['code'] == 403
    assert request(profiles, admin, dict(userId=uid, tenantId=999), 'PUT')['code'] != 200
    rows = api(manage + 'users/select?userName=' + str(uid), admin)['rows']
    assert any(r['userId'] == uid and 'idcardMasked' not in r for r in rows)
    msg = api(manage + 'messages', admin, dict(userId=uid, msgTitle=suffix, msgContent='hello'))['data']
    assert api(manage + 'messages/list?userId=' + str(uid), admin)['rows'][0]['userName'] == login['username']
    api(root + 'messages/' + str(msg['id']) + '/read', token, method='POST')
    assert api(manage + 'messages/list?readStatus=1&userId=' + str(uid), admin)['rows'][0]['id'] == msg['id']
    api(assign, admin, dict(userId=uid, groupId=1))
    assert api(manage + 'user-members/list?userId=' + str(uid), admin)['rows'][0]['groupId'] == 1
    api(groups + '/' + str(gid), admin, method='DELETE')
    api(profiles, admin, dict(userId=uid, nickName='fixture'), 'PUT')
    assert api(profiles + '/list?userId=' + str(uid), admin)['rows'][0]['nickName'] == 'fixture'
    old = api('login', body=login)['token']
    login['password'] = 'Q!1' + secrets.token_hex(6)
    api(profiles + '/reset-password', admin, dict(userId=uid, password=login['password']), 'PUT')
    assert request('getInfo', old)['code'] == 401
    current = api('login', body=login)['token']
    api(profiles + '/' + str(uid), admin, method='DELETE')
    assert request('getInfo', current)['code'] == 401
    print('tenant capabilities, atomic profile lifecycle, membership, messages and permission checks passed')


if __name__ == '__main__':
    main()
