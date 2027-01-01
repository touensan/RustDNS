"""Run only on an isolated loopback fixture with worker and mail loopback enabled.
Requires G3_PORT, G3_PASSWORD, registration enabled, captcha off. Replaces SMTP.
"""
import datetime
import email
import http.client
import os
import queue
import re
import secrets
import socketserver
import threading
import time

from wave3_acceptance import api, request, race


inbox = queue.Queue()


class SMTP(socketserver.StreamRequestHandler):
    def handle(self):
        self.connection.settimeout(8)
        self.wfile.write(b'220 fixture\r\n')
        while line := self.rfile.readline():
            reply = b'250 OK'
            if line.startswith(b'QUIT'):
                self.wfile.write(b'221 Bye\r\n')
                return
            if line.startswith(b'EHLO'):
                reply = b'250-localhost\r\n250 AUTH PLAIN'
            if line.startswith(b'AUTH'):
                reply = b'235 Accepted'
            if line.startswith(b'DATA'):
                self.wfile.write(b'354 Send\r\n')
                raw = b''
                while part := self.rfile.readline():
                    if part == b'.\r\n':
                        break
                    raw += part
                inbox.put(email.message_from_bytes(raw))
            self.wfile.write(reply + b'\r\n')


def page(host, path='/'):
    conn = http.client.HTTPConnection('127.0.0.1', int(os.environ['G3_PORT']), timeout=10)
    conn.request('GET', path, headers={'Host': host, 'Accept': 'text/html'})
    res = conn.getresponse()
    content = res.read().decode()
    conn.close()
    return res.status, content


def check(admin, smtp):
    name = 'g' + secrets.token_hex(5)
    address = name + '@example.test'
    cfg = 'dnsr1/system-config/admin/config'
    opts = {'smtpHost': '127.0.0.1', 'smtpPort': str(smtp.server_address[1]),
            'username': 'robot@example.test', 'sslEnabled': '0', 'tlsEnabled': '0',
            'enabled': '1', 'emailCodeEnabled': '1', 'registerEmailCodeEnabled': '1'}
    api(cfg, admin, {'mail.'+k: v for k, v in opts.items()}, 'PUT')
    assert api(cfg+'/test/mail', admin, {})['data']['success']
    assert request(cfg+'/test/arbitrary', admin, {})['code'] != 200

    def code():
        while True:
            msg = inbox.get(timeout=8)
            if address in msg['To']:
                return re.search(rb'(?<!\d)\d{6}(?!\d)', msg.get_payload(decode=True))[0].decode()

    api('register/emailCode', body=dict(email=address))
    assert request('register/emailCode', body=dict(email=address))['code'] != 200
    user = dict(username=name, email=address, password='Aa1!'+secrets.token_hex(6))
    assert request('register', body=user)['code'] != 200
    api('register', body=dict(**user, emailCode=code()))
    token = api('login', body=user)['token']
    api('forgot-password/emailCode', body=dict(email=address))
    reset = dict(email=address, password='Ab2!'+secrets.token_hex(6), emailCode=code())
    time.sleep(.2)
    results = race(lambda _: request('forgot-password/reset', body=reset)['code'], 2)
    assert results.count(200) == 1, results
    assert request('getInfo', token)['code'] != 200
    token = api('login', body=dict(username=name, password=reset['password']))['token']
    print('SMTP, throttle, code consumption and session revocation passed')
    seo = 'dnsr1/seo/admin/'
    dashboard = 'dnsr1/dashboard/admin/overview'
    for path in (seo+'sites/list', dashboard, cfg, 'monitor/online/list', 'monitor/job/list'):
        assert request(path, token)['code'] != 200, path
    host = name+'.example.test'
    site = api(seo+'sites', admin, dict(domain=host, siteName=name, status='0',
               rssEnabled='1', sitemapEnabled='1'))['data']
    article = dict(siteId=site, title='Test '+name, contentHtml='<p>Content</p>', publishStatus='DRAFT')
    aid = api(seo+'articles', admin, article)['data']
    path = f'/{site}/{aid}.html'
    assert page(host, path)[0] == 404
    api(seo+f'articles/{aid}/publish', admin, {})
    for p in ('/', path, '/rss.xml', '/sitemap.xml', '/robots.txt'):
        status, text = page(host, p)
        assert status == 200 and (p != path or article['title'] in text), (p, status)
    assert page('no-such.example.test')[0] == 404
    assert page('localhost', path)[0] == 404
    api(seo+f'articles/{aid}/unpublish', admin, {})
    assert page(host, path)[0] == 404
    due = datetime.datetime.now(datetime.timezone.utc) + datetime.timedelta(seconds=3)
    article.update(publishStatus='SCHEDULED', publishedAt=due.strftime('%Y-%m-%dT%H:%M:%SZ'))
    aid = api(seo+'articles', admin, article)['data']
    path = f'/{site}/{aid}.html'
    assert page(host, path)[0] == 404
    event = dict(eventId=name, path='/demo?private=1', visitorId=name)
    recorded = race(lambda _: api('dnsr1/public/visit', body=event)['data']['recorded'])
    assert sum(recorded) == 1, recorded
    overview = api(dashboard+'?days=7', admin)['data']
    assert overview['traffic']['pageViews'] and len(overview['trafficTrend']['labels']) == 7
    assert request(dashboard+'?days=999', admin)['code'] != 200
    assert api('monitor/online/list', admin)['total'] >= 2
    job = dict(jobName=name, jobGroup='DEFAULT', invokeTarget='session.purgeExpired',
               cronExpression='0 0/10 * * * ?', status='1')
    assert request('monitor/job', admin, dict(job, invokeTarget='other'))['code'] != 200
    api('monitor/job', admin, job)
    assert request('monitor/job', admin, job)['code'] != 200
    jid = next(j['jobId'] for j in api('monitor/job/list', admin)['rows'] if j['jobName'] == name)
    api('monitor/job/run', admin, dict(jobId=jid), 'PUT')
    assert api('monitor/jobLog/list', admin)['total'] >= 1
    api(f'monitor/job/{jid}', admin, method='DELETE')
    for _ in range(20):
        if page(host, path)[0] == 200:
            break
        time.sleep(1)
    assert article['title'] in page(host, path)[1]
    print('Host, article lifecycle, visits, overview, online, jobs and permissions passed', host)


if __name__ == '__main__':
    admin = api('login', body=dict(username='admin', password=os.environ['G3_PASSWORD']))['token']
    with socketserver.ThreadingTCPServer(('127.0.0.1', 0), SMTP) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        try:
            check(admin, server)
        finally:
            api('dnsr1/system-config/admin/config', admin, {'mail.enabled': '0'}, 'PUT')
            server.shutdown()
