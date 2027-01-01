"""Loopback-only acceptance. Use a disposable G3-style fixture, never a shared site."""
import http.client
import json
import os
import secrets
from pathlib import Path
from urllib.parse import urlencode

from wave3_acceptance import api, request


def raw(path, token, body=None, typ=None):
    con = http.client.HTTPConnection('127.0.0.1', int(os.environ['G3_PORT']), timeout=15)
    headers = {'Authorization': 'Bearer ' + token}
    if typ:
        headers['Content-Type'] = typ
    con.request('GET' if body is None else 'POST', '/prod-api/common/' + path, body, headers)
    res = con.getresponse()
    content = res.read()
    con.close()
    return content


def main():
    admin = api('login', body=dict(username='admin', password=os.environ['G3_PASSWORD']))['token']
    name = 'n' + secrets.token_hex(5)
    account = dict(username=name, password='N!1' + secrets.token_hex(6), email=name + '@example.test')
    api('register', body=account)
    user = api('login', body=account)['token']
    path = 'system/notice'
    item = dict(noticeTitle=name, noticeType='2', status='0', popupFlag=1,
                noticeContent='<p class="note"><strong>fixture</strong></p>')
    assert request(path, user, item)['code'] == 403
    api(path, admin, item)
    rows = api(path + '/list?noticeTitle=' + name, admin)['rows']
    assert len(rows) == 1
    nid = str(rows[0]['noticeId'])
    entry = path + '/' + nid
    public = path + '/user/' + nid
    detail = api(entry, admin)['data']
    assert detail['popupFlag'] == 1
    assert api(public, user)['data']['noticeContent'] == '<p><strong>fixture</strong></p>'
    api(path + '/markReadAll?ids=' + nid, user, method='POST')
    assert api(public, user)['data']['isRead']
    api(path, admin, dict(detail, status='1'), 'PUT')
    assert request(public, user)['code'] == 404
    api(path, admin, dict(detail, publishTime='2099-01-01 00:00:00'), 'PUT')
    assert request(public, user)['code'] == 404
    assert request(entry, user, method='DELETE')['code'] == 403
    api(entry, admin, method='DELETE')
    assert request(entry, admin)['code'] == 404
    for url in ['monitor/logininfor/1', 'monitor/operlog/1']:
        assert request(url, user, method='DELETE')['code'] == 403
        assert request(url + ',0', admin, method='DELETE')['code'] == 400
    unlock = 'monitor/logininfor/unlock/' + name
    assert request(unlock, user)['code'] == 403
    api(unlock, admin)
    boundary = secrets.token_hex(12)
    form = b''
    image = b'GIF89a' + secrets.token_bytes(12)
    for filename in ['one.gif', 'two.gif']:
        form += (f'--{boundary}\r\nContent-Disposition: form-data; name="files"; filename="{filename}"\r\n'
                 'Content-Type: image/gif\r\n\r\n').encode() + image + b'\r\n'
    form += f'--{boundary}--\r\n'.encode()
    upload = json.loads(raw('uploads', user, form, 'multipart/form-data; boundary=' + boundary))
    assert upload['originalFilenames'] == 'one.gif,two.gif'
    for ref in upload['urls'].split(','):
        assert raw('download/resource?' + urlencode(dict(resource=ref)), user) == image
    assert json.loads(raw('download?fileName=invalid%2Fname', user))['code'] == 400
    if os.environ.get('NOTICE_TEST_DATA_DIR'):
        root = Path(os.environ['NOTICE_TEST_DATA_DIR']) / 'private/downloads/1'
        root.mkdir(parents=True, exist_ok=True)
        filename = secrets.token_hex(12) + '.txt'
        with (root / filename).open('xb') as f:
            f.write(b'fixture')
        url = 'download?fileName=' + filename + '&delete=true'
        assert json.loads(raw(url, user))['code'] == 404
        assert raw(url, admin) == b'fixture'
        assert not (root / filename).exists()
    print('notice lifecycle, publication, monitor authorization and download scope passed')


if __name__ == '__main__':
    main()
