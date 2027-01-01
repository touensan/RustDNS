"""Loopback-only disposable Wave 6.1 fixture. Requires registration and disabled captcha."""
import http.client
import io
import os
import secrets
import zipfile
from wave3_acceptance import api, request


def _export_users(token):
    con = http.client.HTTPConnection('127.0.0.1', int(os.environ['G3_PORT']), timeout=30)
    con.request('POST', '/prod-api/system/user/export', b'',
                {'Authorization': 'Bearer ' + token, 'Content-Type': 'application/x-www-form-urlencoded'})
    res = con.getresponse()
    raw = res.read()
    con.close()
    with zipfile.ZipFile(io.BytesIO(raw)) as z:
        return z.read('xl/worksheets/sheet1.xml').decode()


def main():
    admin = api('login', body=dict(username='admin', password=os.environ['G3_PASSWORD']))['token']
    name = 'org' + secrets.token_hex(5)
    account = dict(username=name, password='G!1' + secrets.token_hex(6), email=name + '@example.test')
    api('register', body=account)
    user = api('login', body=account)['token']
    uid = api('getInfo', user)['user']['userId']
    dept = 'system/dept'
    post = 'system/post'
    role = 'system/role'
    member = role + '/authUser/'
    doc = dict(parentId=100, deptName=name, status='0', orderNum=1)
    assert request(dept, user, doc)['code'] == 403
    api(dept, admin, doc)

    def locate(label):
        return next(d for d in api(dept + '/list', admin)['data'] if d['deptName'] == label)

    parent = locate(name)
    did = parent['deptId']
    api(dept, admin, dict(doc, deptName=name+'child', parentId=did))
    child = locate(name+'child')
    assert request(dept, admin, dict(parent, parentId=child['deptId']), 'PUT')['code'] != 200
    assert request(f'{dept}/{did}', admin, method='DELETE')['code'] != 200
    api(dept, admin, dict(child, parentId=100), 'PUT')
    assert locate(name+'child')['ancestors'] == '0,100'
    api(dept+'/updateSort', admin, dict(deptIds=str(did), orderNums='9'), 'PUT')
    assert locate(name)['orderNum'] == 9
    assert request(dept+'/updateSort', admin, dict(deptIds=str(did), orderNums='1,2'), 'PUT')['code'] != 200
    menus = api('system/menu/list', admin)['data']
    if menus:
        m = menus[0]
        api('system/menu/updateSort', admin, dict(menuIds=str(m['menuId']), orderNums=str(m['orderNum'])), 'PUT')
    api(post, admin, dict(postName=name, postCode=name, postSort=1, status='0'))
    job = next(item for item in api(post+'/list?pageSize=200', admin)['rows'] if item['postCode'] == name)
    api(post, admin, dict(job, postSort=3), 'PUT')
    post_uri = post + '/' + str(job['postId'])
    assert api(post_uri, admin)['data']['postSort'] == 3
    api(post_uri, admin, method='DELETE')

    # Create temporary button menus for system:user:{query,export,add,edit,resetPwd} to test dataScope enforcement.
    btn_ids = []
    for suffix, perm in [('q', 'system:user:query'), ('e', 'system:user:export'),
                         ('a', 'system:user:add'), ('u', 'system:user:edit'), ('r', 'system:user:resetPwd')]:
        mname = name + suffix
        api('system/menu', admin, dict(parentId=100, menuName=mname, orderNum=99, path=mname,
                                       menuType='F', perms=perm, visible='0', status='0'))
        mid = next(m['menuId'] for m in api('system/menu/list', admin)['data'] if m['menuName'] == mname)
        btn_ids.append(mid)

    api(role, admin, dict(roleKey=name, roleName=name, roleSort=1, menuIds=[100, *btn_ids]))
    rid = next(row['roleId'] for row in api(role+'/list?roleKey='+name, admin)['rows'] if row['roleKey']==name)
    scope = dict(roleId=rid, dataScope='2', deptCheckStrictly=True, deptIds=[100, did])
    api(role+'/dataScope', admin, scope, 'PUT')
    assert api(f'{role}/deptTree/{rid}', admin)['checkedKeys'] == [did]
    assert request(f'{dept}/{did}', admin, method='DELETE')['code'] != 200
    args = f'?roleId={rid}&userIds={uid}'
    query = f'?roleId={rid}&userName={name}'
    assert api(member+'unallocatedList'+query, admin)['total'] == 1
    assert request(member+'selectAll'+args+',1', admin, method='PUT')['code'] != 200
    assert request(member+'selectAll'+args, user, method='PUT')['code'] == 403
    api(member+'selectAll'+args, admin, method='PUT')
    assert request('getInfo', user)['code'] == 401
    assert api(member+'allocatedList'+query, admin)['total'] == 1

    # Enforce role dataScope='2' (only dept `did`) vs out-of-scope user in dept 100.
    api(role+'/dataScope', admin, dict(roleId=rid, dataScope='2', deptCheckStrictly=True, deptIds=[did]), 'PUT')
    in_name = name + 'in'
    out_name = name + 'out'
    api('system/user', admin, dict(deptId=did, userName=in_name, nickName='InScope',
                                   email=in_name+'@example.test', password='P!1'+secrets.token_hex(6),
                                   status='0', roleIds=[2]))
    api('system/user', admin, dict(deptId=100, userName=out_name, nickName='OutScope',
                                   email=out_name+'@example.test', password='P!1'+secrets.token_hex(6),
                                   status='0', roleIds=[2]))
    in_id = api('system/user/list?userName='+in_name, admin)['rows'][0]['userId']
    out_id = api('system/user/list?userName='+out_name, admin)['rows'][0]['userId']
    scoped = api('login', body=account)['token']
    assert api('system/user/list?userName='+in_name, scoped)['total'] == 1
    assert api('system/user/list?userName='+out_name, scoped)['total'] == 0
    assert api(f'system/user/{in_id}', scoped)['data']['userName'] == in_name
    assert request(f'system/user/{out_id}', scoped)['code'] == 404
    # Transactional write dataScope enforcement: cannot create in dept 100, move to dept 100, or reset pwd of out_id!
    assert request('system/user', scoped, dict(
        deptId=100, userName=name+'badcreate', nickName='Bad', email=name+'bc@example.test',
        password='P!1'+secrets.token_hex(6), status='0', roleIds=[2]
    ))['code'] == 403
    assert request('system/user', scoped, dict(
        userId=in_id, deptId=100, nickName='MovedOut', email=in_name+'@example.test', status='0'
    ), 'PUT')['code'] == 403
    assert request('system/user/resetPwd', scoped, dict(
        userId=out_id, password='Q!1'+secrets.token_hex(6)
    ), 'PUT')['code'] in (403, 404)
    exp_xml = _export_users(scoped)
    assert in_name in exp_xml and out_name not in exp_xml
    # Narrow role to self-only (dataScope='5'); session must invalidate and hide dept peer.
    api(role+'/dataScope', admin, dict(roleId=rid, dataScope='5', deptCheckStrictly=True, deptIds=[]), 'PUT')
    assert request('getInfo', scoped)['code'] == 401
    self_only = api('login', body=account)['token']
    assert api('system/user/list?userName='+in_name, self_only)['total'] == 0
    assert api('system/user/list?userName='+name, self_only)['total'] == 1

    # Multi-role regression: an unrelated dataScope='1' role (granting only system:post:list, menu 104)
    # must NOT widen visibility on system:user:list, detail, or export!
    api(role, admin, dict(roleKey=name+'wide', roleName=name+'wide', roleSort=2, dataScope='1', menuIds=[104]))
    wide_rid = next(row['roleId'] for row in api(role+'/list?roleKey='+name+'wide', admin)['rows'] if row['roleKey']==name+'wide')
    api(member+f'selectAll?roleId={wide_rid}&userIds={uid}', admin, method='PUT')
    assert request('getInfo', self_only)['code'] == 401
    combo = api('login', body=account)['token']
    assert api('system/user/list?userName='+in_name, combo)['total'] == 0
    assert api('system/user/list?userName='+out_name, combo)['total'] == 0
    assert request(f'system/user/{in_id}', combo)['code'] == 404
    combo_xml = _export_users(combo)
    assert in_name not in combo_xml and out_name not in combo_xml and name in combo_xml
    api(member+f'cancelAll?roleId={wide_rid}&userIds={uid}', admin, method='PUT')
    api(role+'/'+str(wide_rid), admin, method='DELETE')

    api(f'system/user/{in_id},{out_id}', admin, method='DELETE')
    api(member+'cancel', admin, dict(roleId=str(rid), userId=uid), 'PUT')
    assert api(member+'allocatedList'+query, admin)['total'] == 0
    api(member+'selectAll'+args, admin, method='PUT')
    api(member+'cancelAll'+args, admin, method='PUT')
    api(role+'/'+str(rid), admin, method='DELETE')
    for mid in btn_ids:
        api(f'system/menu/{mid}', admin, method='DELETE')
    for key in [did, child['deptId']]:
        api(f'{dept}/{key}', admin, method='DELETE')
    print('department, sorting, post, role membership, dataScope enforcement and session invalidation passed')


if __name__ == '__main__':
    main()
