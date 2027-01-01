"""Use only against disposable loopback test data with registration enabled."""
import http.client
import io
import json
import os
import secrets
import struct
import zipfile
from xml.sax.saxutils import escape
from wave3_acceptance import api


def post(path, token, body=b'', mime='application/x-www-form-urlencoded'):
    conn = http.client.HTTPConnection('127.0.0.1', int(os.environ['G3_PORT']), timeout=45)
    conn.request('POST', '/prod-api/' + path, body,
                 {'Authorization': 'Bearer ' + token, 'Content-Type': mime})
    res = conn.getresponse()
    content = res.read()
    conn.close()
    return content


def sheet(raw):
    with zipfile.ZipFile(io.BytesIO(raw)) as z:
        return z.read('xl/worksheets/sheet1.xml').decode()


def _biff_rec(rec_id, payload):
    return struct.pack('<HH', rec_id, len(payload)) + payload


def _biff_label(row, col, text):
    enc = text.encode('utf-16le')
    payload = struct.pack('<HHHHB', row, col, 0, len(enc) // 2, 1) + enc
    return _biff_rec(0x0204, payload)


def _biff_number(row, col, val):
    return _biff_rec(0x0203, struct.pack('<HHHd', row, col, 0, float(val)))


def build_biff8_xls(rows, dim_rows=None, dim_cols=None, extra_records=()):
    """Build a genuine OLE2 + BIFF8 .xls workbook without external packages."""
    bof_global = struct.pack('<HH12x', 0x0600, 0x0005)
    bof_sheet = struct.pack('<HH12x', 0x0600, 0x0010)
    globals_buf = bytearray()
    globals_buf += _biff_rec(0x0809, bof_global)
    globals_buf += _biff_rec(0x0042, struct.pack('<H', 1200))
    bs_pos = len(globals_buf)
    globals_buf += _biff_rec(0x0085, struct.pack('<IHBB', 0, 0, 5, 0) + b'Users')
    globals_buf += _biff_rec(0x000A, b'')
    struct.pack_into('<I', globals_buf, bs_pos + 4, len(globals_buf))

    wb = bytearray(globals_buf)
    wb += _biff_rec(0x0809, bof_sheet)
    nr = len(rows) if dim_rows is None else dim_rows
    nc = max((len(r) for r in rows), default=0) if dim_cols is None else dim_cols
    wb += _biff_rec(0x0200, struct.pack('<IIHHH', 0, nr, 0, nc, 0))
    for r_idx, row in enumerate(rows):
        for c_idx, val in enumerate(row):
            if val is None or val == '':
                continue
            if isinstance(val, (int, float)):
                wb += _biff_number(r_idx, c_idx, val)
            else:
                wb += _biff_label(r_idx, c_idx, str(val))
    for rec in extra_records:
        wb += rec
    wb += _biff_rec(0x000A, b'')
    if len(wb) < 4096:
        wb += b'\x00' * (4096 - len(wb))
    wb_sectors = (len(wb) + 511) // 512
    wb += b'\x00' * (wb_sectors * 512 - len(wb))

    header = bytearray(512)
    header[0:8] = b'\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1'
    struct.pack_into('<HHHH', header, 24, 0x003E, 0x0003, 0xFFFE, 9)
    struct.pack_into('<H', header, 32, 6)
    struct.pack_into('<II', header, 44, 1, 1)
    struct.pack_into('<II', header, 56, 4096, 0xFFFFFFFE)
    struct.pack_into('<I', header, 68, 0xFFFFFFFE)
    struct.pack_into('<I', header, 76, 0)
    for i in range(1, 109):
        struct.pack_into('<I', header, 76 + i * 4, 0xFFFFFFFF)

    fat = bytearray(b'\xFF' * 512)
    struct.pack_into('<II', fat, 0, 0xFFFFFFFD, 0xFFFFFFFE)
    for i in range(wb_sectors):
        nxt = (2 + i + 1) if i + 1 < wb_sectors else 0xFFFFFFFE
        struct.pack_into('<I', fat, (2 + i) * 4, nxt)

    directory = bytearray(512)

    def put_dir(offset, name, kind, child, start, length):
        enc = (name + '\0').encode('utf-16le')
        directory[offset:offset + len(enc)] = enc
        struct.pack_into('<HBB', directory, offset + 64, len(enc), kind, 1)
        struct.pack_into('<III', directory, offset + 68, 0xFFFFFFFF, 0xFFFFFFFF, child)
        struct.pack_into('<II', directory, offset + 116, start, length)

    put_dir(0, 'Root Entry', 5, 1, 0xFFFFFFFE, 0)
    put_dir(128, 'Workbook', 2, 0xFFFFFFFF, 2, len(wb))
    return bytes(header + fat + directory + wb)


def upload_workbook(raw, filename, update='0', token=None):
    boundary = secrets.token_hex(12)
    body = (('--' + boundary + f'\r\nContent-Disposition: form-data; name="file"; filename="{filename}"\r\n\r\n').encode()
            + raw + ('\r\n--' + boundary + '--\r\n').encode())
    return json.loads(post('system/user/importData?updateSupport=' + str(update), token,
                           body, 'multipart/form-data; boundary=' + boundary))


def main():
    admin = api('login', body=dict(username='admin', password=os.environ['G3_PASSWORD']))['token']
    prefix = 'im' + secrets.token_hex(4)
    account = dict(username=prefix, password='G!1' + secrets.token_hex(6), email=prefix + '@example.test')
    api('register', body=account)
    user = api('login', body=account)['token']
    for path in ('system/user', 'system/post', 'system/config', 'system/role', 'system/dict/type',
                 'system/dict/data', 'monitor/logininfor', 'monitor/operlog'):
        assert json.loads(post(path + '/export', user))['code'] == 403
        assert '<sheetData>' in sheet(post(path + '/export', admin))
    cfg_xml = sheet(post('system/config/export', admin))
    assert 'sys.account.captchaEnabled' in cfg_xml
    # Non-allowlisted config values (like blackIPList or custom secrets) must be redacted.
    secret_key = 'mail.smtpPwd.' + prefix
    api('system/config', admin, dict(configName='Secret Fixture', configKey=secret_key,
                                     configValue='TopSecretValue123!', configType='N'))
    try:
        cfg_xml2 = sheet(post('system/config/export', admin, ('configKey=' + secret_key).encode()))
        assert 'TopSecretValue123!' not in cfg_xml2 and '***' in cfg_xml2
    finally:
        rows = api('system/config/list?configKey=' + secret_key, admin)['rows']
        if rows:
            api('system/config/' + str(rows[0]['configId']), admin, method='DELETE')

    template = post('system/user/importTemplate', admin)
    assert '登录名称' in sheet(template)

    def send_xlsx(names, update='0', token=admin):
        rows = ''
        for name in names:
            cells = ('', name, '=A&B', name + '@example.test', '01350000000', '未知', '正常')
            rows += '<row>' + ''.join('<c t="inlineStr"><is><t>' + escape(v) + '</t></is></c>' for v in cells) + '</row>'
        stream = io.BytesIO()
        with zipfile.ZipFile(io.BytesIO(template)) as src, zipfile.ZipFile(stream, 'w', zipfile.ZIP_DEFLATED) as dst:
            for item in src.namelist():
                dst.writestr(item, src.read(item).replace(b'</sheetData>', rows.encode() + b'</sheetData>'))
        return upload_workbook(stream.getvalue(), 'users.xlsx', update, token)['code']

    name = prefix + 'new'
    # Browser sends numeric 0/1 as well as true/false; invalid values must fail.
    assert send_xlsx([name], 'yes') == 400
    assert send_xlsx([name], '0', token=user) == 403
    assert send_xlsx([name, 'admin'], '1') == 403
    assert api('system/user/list?userName=' + name, admin)['total'] == 0
    assert send_xlsx([name], '0') == 200
    assert send_xlsx([name], '0') != 200
    assert send_xlsx([name], '1') == 200
    assert send_xlsx([name], 'true') == 200
    xml = sheet(post('system/user/export', admin, ('userName=' + name).encode()))
    assert '=A&amp;B' in xml and '<f>' not in xml and '01350000000' in xml and xml.count('<row>') == 2

    # Real BIFF8 .xls end-to-end: Chinese headers, numeric dept/phone, disabled status sync,
    # omitted-column update preservation, explicit re-enable, and sparse-bomb/oversize rejection.
    xls_user = prefix + 'xls'
    xls_create = build_biff8_xls([
        ['部门编号', '登录名称', '用户名称', '用户邮箱', '手机号码', '用户性别', '账号状态'],
        [100, xls_user, 'XLS初始用户', xls_user + '@example.test', 13800138000, '男', '停用'],
    ])
    assert upload_workbook(xls_create, 'users.xls', '0', admin)['code'] == 200
    assert upload_workbook(xls_create, 'users.xls', '0', admin)['code'] != 200
    u_row = api('system/user/list?userName=' + xls_user, admin)['rows'][0]
    p_row = api('dnsr1/user-tenant/admin/profiles/list?userName=' + xls_user, admin)['rows'][0]
    assert u_row['deptId'] == 100 and u_row['phonenumber'] == '13800138000' and u_row['status'] == '1'
    assert p_row['status'] == '1' and p_row['accountStatus'] == '1'

    # Minimal 2-column update must preserve email/phone/sex and NEVER reactivate disabled status.
    xls_minimal = build_biff8_xls([
        ['登录名称', '用户名称'],
        [xls_user, 'XLS更新昵称'],
    ])
    assert upload_workbook(xls_minimal, 'minimal.xls', '1', admin)['code'] == 200
    u_row2 = api('system/user/list?userName=' + xls_user, admin)['rows'][0]
    p_row2 = api('dnsr1/user-tenant/admin/profiles/list?userName=' + xls_user, admin)['rows'][0]
    assert u_row2['nickName'] == 'XLS更新昵称'
    assert u_row2['email'] == xls_user + '@example.test' and u_row2['phonenumber'] == '13800138000'
    assert u_row2['sex'] == '0' and u_row2['status'] == '1' and p_row2['status'] == '1'

    # Explicit status change to 正常 synchronizes both sys_user and dnsr1_user_profile.
    xls_enable = build_biff8_xls([
        ['登录名称', '用户名称', '账号状态'],
        [xls_user, 'XLS启用昵称', '正常'],
    ])
    assert upload_workbook(xls_enable, 'enable.xls', '1', admin)['code'] == 200
    u_row3 = api('system/user/list?userName=' + xls_user, admin)['rows'][0]
    p_row3 = api('dnsr1/user-tenant/admin/profiles/list?userName=' + xls_user, admin)['rows'][0]
    assert u_row3['status'] == '0' and p_row3['status'] == '0' and u_row3['phonenumber'] == '13800138000'

    # Reject sparse-bomb .xls, >200-row .xls, and invalid non-Excel payload.
    xls_bomb = build_biff8_xls([['登录名称', '用户名称']], extra_records=[_biff_number(50000, 200, 1.0)])
    assert upload_workbook(xls_bomb, 'bomb.xls', '0', admin)['code'] == 400
    xls_too_many = build_biff8_xls(
        [['登录名称', '用户名称']] + [[f'{prefix}r{i}', f'Row{i}'] for i in range(201)]
    )
    assert upload_workbook(xls_too_many, 'many.xls', '0', admin)['code'] == 400
    assert upload_workbook(b'not-a-valid-xls', 'bad.xls', '0', admin)['code'] == 400

    print('8 exports, config redaction, template, xlsx/xls import/update, status sync and DoS bounds passed')


if __name__ == '__main__':
    main()
