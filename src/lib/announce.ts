/**
 * What a screen reader says without the focus moving: results, faults,
 * "Copied". One quiet region per window, made by `mount.tsx`.
 */
let region: HTMLElement | null = null;

export function addLiveRegion(): void {
  region = document.createElement('div');
  region.className = 'sr-only';
  region.setAttribute('role', 'status');
  region.setAttribute('aria-live', 'polite');
  document.body.append(region);
}

export function announce(text: string): void {
  // A new element each time, so that the same words are said again.
  const line = document.createElement('p');
  line.textContent = text;
  region?.replaceChildren(line);
}
