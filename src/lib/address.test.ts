import { describe, expect, it } from 'vitest';
import { isUnencrypted } from './address';

describe('isUnencrypted', () => {
  it('warns about plain HTTP to another device', () => {
    for (const address of ['http://192.168.1.20:5000', ' HTTP://server.local/v1 ']) {
      expect(isUnencrypted(address)).toBe(true);
    }
  });

  it('says nothing about this computer, HTTPS, or what is no address', () => {
    for (const address of [
      'http://localhost:11434/v1',
      'http://127.0.0.1:5000',
      'http://[::1]:5000',
      'https://192.168.1.20',
      '192.168.1.20',
      '',
      null,
    ]) {
      expect(isUnencrypted(address)).toBe(false);
    }
  });
});
