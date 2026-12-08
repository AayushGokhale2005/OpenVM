#!/usr/bin/env python3
"""Exercise actual pause/resume, request activity and its privacy boundary on Ubuntu.
Requires an already running updated service. Creates and discards its own VM.
"""
import concurrent.futures
import json
import os
from pathlib import Path
import socket
import subprocess
import time
import urllib.request
import urllib.error

root = Path(__file__).resolve().parents[2]
data = Path(os.environ.get('OPENVM_DATA_DIR', Path.home() / '.openvm'))
endpoint = json.loads((data / 'endpoint.json').read_text())
cli = root / 'target/release/openvm'
checks = []


def check(name, condition):
    assert condition, name
    checks.append(name)
    print('PASS:', name, flush=True)


def request(path, body=None, auth=True):
    headers = {'Content-Type': 'application/json'}
    if auth:
        headers['Authorization'] = 'Bearer ' + endpoint['token']
    payload = None if body is None else json.dumps(body).encode()
    with urllib.request.urlopen(urllib.request.Request(endpoint['url'] + path, data=payload, headers=headers), timeout=60) as response:
        return json.load(response)


def rejected(path, body=None, auth=True):
    try:
        request(path, body, auth)
        return 0
    except urllib.error.HTTPError as error:
        return error.code


def qmp_status(id):
    with socket.socket(socket.AF_UNIX) as connection:
        connection.settimeout(5)
        connection.connect(str(data / 'sessions' / id / 'qmp.sock'))
        stream = connection.makefile('rwb')
        json.loads(stream.readline())
        for command in ('qmp_capabilities', 'query-status'):
            stream.write(json.dumps({'execute': command}).encode() + b'\n')
            stream.flush()
            while True:
                value = json.loads(stream.readline())
                if 'return' in value:
                    break
        return value['return']['running']


id = None
try:
    check('activity requires bearer authentication', rejected('/v1/activity', auth=False) == 401)
    session = json.loads(subprocess.check_output([str(cli), 'create', '--name', 'Workspace acceptance', '--memory', '768', '--wait'], text=True))
    id = session['id']
    path = '/v1/sessions/' + id
    request(path + '/pause', {})
    check('QMP confirms CPU execution paused', not qmp_status(id))
    status = request('/v1/status')
    check('API reports paused state', next(s for s in status['sessions'] if s['id'] == id)['status'] == 'paused')
    check('shell is rejected while paused', rejected(path + '/exec', {'command': 'true'}) == 400)
    request(path + '/resume', {})
    check('QMP confirms CPU execution resumed', qmp_status(id))
    marker = 'PRIVATE_COMMAND_MUST_NOT_BE_LOGGED'
    output = request(path + '/exec', {'command': 'printf ' + marker})
    check('shell works after resume', output['stdout'] == marker and output['exit_code'] == 0)
    with concurrent.futures.ThreadPoolExecutor() as pool:
        running = pool.submit(request, path + '/exec', {'command': 'sleep 3'})
        for _ in range(30):
            status = request('/v1/status')
            if next(s for s in status['sessions'] if s['id'] == id)['active_commands']:
                break
            time.sleep(.1)
        check('pause refuses an in-flight guest operation', rejected(path + '/pause', {}) == 400)
        running.result()
    # Completion records are published immediately after the HTTP response.
    time.sleep(.1)
    log = request('/v1/activity')
    actions = {event['action'] for event in log if event['session_id'] == id}
    check('external CLI/API operations appear in activity', {'Computer paused', 'Computer resumed', 'Shell command executed'} <= actions)
    check('activity contains no commands, output or bearer token', marker not in json.dumps(log) and endpoint['token'] not in json.dumps(log))
    check('failed operations have a failed outcome', any(not event['succeeded'] for event in log))
    for _ in range(130):
        rejected('/v1/sessions/nonexistent/memory', {'mib': 512})
    check('activity is bounded at 128 records', len(request('/v1/activity')) == 128)
finally:
    if id:
        subprocess.run([str(cli), 'destroy', id], check=True, capture_output=True)
    report = {'checks': checks, 'status': 'passed' if len(checks) == 11 else 'incomplete'}
    output = root / 'artifacts/native/workspace-acceptance.json'
    output.write_text(json.dumps(report, indent=2) + '\n')
