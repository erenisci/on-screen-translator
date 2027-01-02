/**
 * Whether what goes to this address can be read on the way: plain HTTP to
 * another device at home. The Rust side refuses it on the internet and allows
 * it here (decision 0011); this only decides whether Settings says so.
 */
export function isUnencrypted(address: string | null): boolean {
  let url: URL;
  try {
    url = new URL((address ?? '').trim());
  } catch {
    return false;
  }
  const isThisComputer =
    url.hostname === 'localhost' || url.hostname === '[::1]' || url.hostname.startsWith('127.');
  return url.protocol === 'http:' && !isThisComputer;
}
