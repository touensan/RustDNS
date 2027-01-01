#!/usr/bin/env python3
"""Exercise a single-writer cutover using only disposable local files.
No production service, database, callback, or reverse proxy is contacted.
"""
import json
from pathlib import Path
import tempfile


class Window:
    def __init__(self, path):
        self.home = path
        self.save('route', 'legacy')
        self.save('writers', ['legacy'])
        self.save('pending', [])
        self.save('applied', [])
        self.save('delta', [])

    def save(self, key, value):
        tmp = self.home / (key + '.new')
        tmp.write_text(json.dumps(value))
        tmp.replace(self.home / key)

    def get(self, key):
        return json.loads((self.home / key).read_text())

    def pause(self):
        self.save('writers', [])
        self.save('route', 'maintenance')

    def switch(self, target, reconciled, inflight):
        if self.get('writers') or not reconciled or inflight:
            return False
        if target == 'legacy' and self.get('delta'):
            return False
        self.save('route', target)
        return True

    def enable(self):
        target = self.get('route')
        if target not in ('legacy', 'rust') or self.get('writers'):
            raise RuntimeError('invalid route or duplicate writer')
        self.save('writers', [target])

    def drain(self):
        if self.get('writers') != [self.get('route')]:
            raise RuntimeError('writers must match routing')
        for event in self.get('pending'):
            if event not in self.get('applied'):
                self.save('applied', self.get('applied') + [event])
                if self.get('route') == 'rust':
                    self.save('delta', self.get('delta') + [event])
        self.save('pending', [])


def check(ok):
    if not ok:
        raise RuntimeError('cutover invariant failed')


def rehearse():
    with tempfile.TemporaryDirectory() as work:
        w = Window(Path(work))
        check(not w.switch('rust', True, 0))
        w.pause()
        w.save('pending', ['order-1', 'order-1'])
        check(not w.switch('rust', False, 0))
        check(not w.switch('rust', True, 1))
        check(w.switch('rust', True, 0))
        # An unhealthy candidate before opening writes can be routed back.
        w.pause()
        check(w.switch('legacy', True, 0))
        w.enable()
        w.drain()
        check(w.get('applied') == ['order-1'])
        w.pause()
        w.save('pending', ['order-1', 'order-2'])
        check(w.switch('rust', True, 0))
        w.enable()
        w.drain()
        w.pause()
        check(not w.switch('legacy', True, 0))
        check(w.get('route') == 'maintenance' and not w.get('writers'))
        check(w.get('delta') == ['order-2'])
        # Simulate confirmed backfill. Real orders require upstream confirmation.
        w.save('reconciled', w.get('delta'))
        w.save('delta', [])
        check(w.switch('legacy', True, 0))
        w.enable()
        check(w.get('writers') == ['legacy'] and w.get('applied') == ['order-1', 'order-2'])
        print('single writer, in-flight gate, deduplication, pre-write rollback and post-write hold passed')


if __name__ == '__main__':
    rehearse()
