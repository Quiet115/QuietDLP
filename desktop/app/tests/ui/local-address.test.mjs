import test from 'node:test';
import assert from 'node:assert/strict';
import {requestWithLocalAddressConsent} from '../../ui/js/confirmation.js';

test('public requests and unrelated failures never ask for permission', async () => {
  const ask = () => assert.fail('Unexpected local address prompt');
  const request = {url: 'https://example.test/media'};
  assert.equal(await requestWithLocalAddressConsent('probe_link', request, async () => 'ok', ask), 'ok');
  await assert.rejects(requestWithLocalAddressConsent('probe_link', request, async () => {
    throw 'invalid_url';
  }, ask), error => error === 'invalid_url');
});

test('a local group is sent again only after consent for its original request', async () => {
  const request = {urls: ['http://localhost/video', 'https://example.test/media'], title: 'Fixture'};
  const calls = [];
  const invoke = async (command, args) => {
    calls.push({command, args});
    if (!args.allowLocalAddress) throw 'local_address_consent_required';
    return {ids: ['first', 'second']};
  };
  await assert.rejects(requestWithLocalAddressConsent('enqueue_group', request, invoke, async () => false),
    error => error === 'local_address_cancelled');
  assert.deepEqual(calls, [{command: 'enqueue_group', args: request}]);
  calls.length = 0;
  assert.deepEqual(await requestWithLocalAddressConsent('enqueue_group', request, invoke, async () => {
    assert.equal(calls.length, 1);
    return true;
  }), {ids: ['first', 'second']});
  assert.deepEqual(calls, [
    {command: 'enqueue_group', args: request},
    {command: 'enqueue_group', args: {...request, allowLocalAddress: true}},
  ]);
});
