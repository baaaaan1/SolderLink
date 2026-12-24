import assert from 'node:assert/strict';
import test from 'node:test';
import { deviceInfoForEvent, formatFirmwareIdentity } from '../src/telemetry.ts';

test('the monitor and verified update use the calibration and display version', () => {
  const info = { cal: 'Nepto', ver: '1' };
  assert.equal(formatFirmwareIdentity(info, '11'), 'Nepto v1');
  assert.equal(formatFirmwareIdentity(info, 11), 'Nepto v1');
  assert.equal(formatFirmwareIdentity({ ...info, cal: null }, '11'), 'v1');
  assert.equal(formatFirmwareIdentity({ ...info, ver: null }, '11'), 'Nepto v11');
  assert.equal(formatFirmwareIdentity(info, null), 'Nepto v1');
});

test('legacy firmware keeps numeric versions and diagnostic IDs distinct', () => {
  const legacy = { cal: null, ver: null };
  assert.equal(formatFirmwareIdentity(legacy, '9'), 'v9');
  assert.equal(formatFirmwareIdentity(legacy, 9), 'v9');
  assert.equal(formatFirmwareIdentity(legacy, 'bench'), 'bench');
  assert.equal(formatFirmwareIdentity(legacy, null), null);
});

test('a different station never inherits the previous calibration or version', () => {
  const first = { model: 'T210', protocol: 1, firmware: '11', cal: 'Nepto', ver: '1' };
  const second = { model: 'T210', protocol: 1, firmware: 'bench', cal: null, ver: null };
  const current = deviceInfoForEvent(undefined, { deviceInfo: first });
  assert.equal(deviceInfoForEvent(current, { state: 'stale' }), first);
  assert.equal(deviceInfoForEvent(current, { state: 'live' }), first);
  for (const state of ['disconnected', 'reconnecting', 'waiting']) {
    assert.equal(deviceInfoForEvent(current, { state }), undefined);
  }
  const next = deviceInfoForEvent(current, { deviceInfo: second });
  assert.equal(formatFirmwareIdentity(next, next.firmware), 'bench');
});
