#!/usr/bin/env python3
"""Real Ubuntu acceptance against an already running local OpenVM service."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time
import urllib.error
import urllib.request
import uuid

parser = argparse.ArgumentParser()
parser.add_argument('--session', required=True, help='Ready GUI session to exercise; it is left running')
parser.add_argument('--cli', default='target/release/openvm')
parser.add_argument('--output', default='artifacts/native')
args = parser.parse_args()
cli = str(Path(args.cli).resolve())
out = Path(args.output)
out.mkdir(parents=True, exist_ok=True)
data = Path(os.environ.get('OPENVM_DATA_DIR', Path.home() / '.openvm'))
report = {'session': args.session, 'checks': []}
owned = []

def call(*arguments, expect=0):
    result = subprocess.run([cli, *arguments], text=True, capture_output=True, timeout=1000)
    if result.returncode != expect:
        raise RuntimeError(f'{arguments[0]} failed: {result.stderr[:1000]} {result.stdout[:1000]}')
    return json.loads(result.stdout)

def check(name, condition):
    if not condition:
        raise AssertionError(name)
    report['checks'].append(name)
    print('PASS:', name, flush=True)

def execute(command, **kwargs):
    return call('exec', args.session, '--command', command, **kwargs)

def screenshot(name):
    path = out / name
    call('screenshot', args.session, '--output', str(path))
    check('valid JPEG: ' + name, path.read_bytes().startswith(b'\xff\xd8'))
    return hashlib.sha256(path.read_bytes()).hexdigest()

try:
    endpoint = json.loads((data / 'endpoint.json').read_text())
    for headers in ({}, {'Authorization': 'Bearer ' + endpoint['token'], 'Origin': 'https://example.invalid'}):
        try:
            urllib.request.urlopen(urllib.request.Request(endpoint['url'] + '/v1/status', headers=headers), timeout=5)
            raise AssertionError('Unauthorized request was accepted')
        except urllib.error.HTTPError as error:
            check('unauthenticated or browser-origin request rejected', error.code == 401)
    release = execute('cat /etc/os-release; python3 -c "print(6*7)"')
    check('real Ubuntu and Python execution', 'ID=ubuntu' in release['stdout'] and '42' in release['stdout'])
    failure = call('exec', args.session, '--command', 'exit 42', expect=1)
    check('guest failure exit code is preserved', failure['exit_code'] == 42)
    screenshot('acceptance-before.jpg')
    call('input', args.session, '--kind', 'key', '--key', 'ctrl+alt+t')
    for _ in range(15):
        windows = execute('DISPLAY=:99 xdotool search --onlyvisible --class xfce4-terminal || true')
        if windows['stdout'].strip():
            break
        time.sleep(0.3)
    time.sleep(0.3)
    marker = 'GUI_AGENT_' + uuid.uuid4().hex[:10]
    guest_file = '/home/ubuntu/.openvm-acceptance-proof'
    call('input', args.session, '--kind', 'text', '--text', f'printf {marker} > {guest_file}')
    call('input', args.session, '--kind', 'key', '--key', 'Return')
    proof = execute('cat ' + guest_file)
    check('GUI-typed command creates a file readable by system access', proof['stdout'] == marker)
    after = screenshot('acceptance-after.jpg')
    check('updated frame differs from earlier capture', after != hashlib.sha256((out / 'acceptance-before.jpg').read_bytes()).hexdigest())
    execute('rm -f ' + guest_file)
    # Verify a separately created headless session and actual temporary-file cleanup.
    first = call('create', '--name', 'Acceptance disposable', '--memory', '768', '--wait')
    owned.append(first['id'])
    file = '/home/ubuntu/.openvm-must-disappear'
    call('exec', first['id'], '--command', 'echo temporary > ' + file)
    directory = data / 'sessions' / first['id']
    check('session RAM and overlay exist while running', (directory / 'ram.bin').exists() and (directory / 'disk.qcow2').exists())
    call('destroy', first['id'])
    owned.remove(first['id'])
    check('destroy removes disk, seed, keys, and RAM backing', not directory.exists())
    process = subprocess.run(['ps', '-p', str(first['pid']), '-o', 'command='], text=True, capture_output=True)
    check('owned QEMU process has stopped', first['id'] not in process.stdout)
    second = call('create', '--name', 'Acceptance fresh', '--memory', '768', '--wait')
    owned.append(second['id'])
    fresh = call('exec', second['id'], '--command', 'test ! -e ' + file + ' && echo CLEAN')
    check('next VM starts without previous filesystem changes', 'CLEAN' in fresh['stdout'])
    call('destroy', second['id'])
    owned.remove(second['id'])
    report['status'] = 'passed'
finally:
    for id in owned:
        try:
            call('destroy', id)
        except Exception:
            pass
    report['host'] = subprocess.check_output(['uname', '-sm'], text=True).strip()
    (out / 'acceptance.json').write_text(json.dumps(report, indent=2) + '\n')
