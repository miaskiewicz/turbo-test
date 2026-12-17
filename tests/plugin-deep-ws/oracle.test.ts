import { afterEach, expect, test } from 'vitest';
import { mockDeep, mockReset } from 'vitest-mock-extended';
import WS from 'vitest-websocket-mock';
afterEach(() => WS.clean());
test('deep argument returns and reset', async () => {
 const m = mockDeep<{ nested: { get(x: string): Promise<number> } }>();
 m.nested.get.calledWith('ok').mockResolvedValue(7);
 expect(await m.nested.get('ok')).toBe(7);
 expect(m.nested.get('other')).toBeUndefined();
 mockReset(m);
 expect(m.nested.get('ok')).toBeUndefined();
});
test('socket messages and close', async () => {
 const server = new WS('ws://localhost:12345');
 const client = new WebSocket('ws://localhost:12345');
 await server.connected;
 client.send('hello');
 await expect(server).toReceiveMessage('hello');
 const received = new Promise(resolve => client.onmessage = event => resolve(event.data));
 server.send('world');
 expect(await received).toBe('world');
 client.close();
 await server.closed;
});
test('deep clear preserves behavior and reset drops async branch', async () => {
 const m = mockDeep<{ nested: { get(x: string): Promise<number> } }>();
 m.nested.get.calledWith('ok').mockRejectedValue(new Error('bad'));
 await expect(m.nested.get('ok')).rejects.toThrow('bad');
 expect(m.nested.get).toHaveBeenCalledWith('ok');
 mockReset(m);
 expect(m.nested.get).not.toHaveBeenCalled();
 expect(m.nested.get('ok')).toBeUndefined();
});
test('socket clean permits same URL again', async () => {
 const first = new WS('ws://localhost:12346');
 const client = new WebSocket('ws://localhost:12346');
 await first.connected;
 WS.clean();
 expect(client.readyState).toBe(WebSocket.CLOSED);
 const second = new WS('ws://localhost:12346');
 const next = new WebSocket('ws://localhost:12346');
 await second.connected;
 next.send('again');
 await expect(second).toReceiveMessage('again');
});
