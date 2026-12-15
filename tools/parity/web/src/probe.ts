export interface ProbeShadow {
  x: number;
  y: number;
  blur: number;
  spread: number;
  color: string;
  inset: boolean;
}

export interface ProbeElement {
  id: string;
  tag: string;
  role: string;
  name: string;
  text: string;
  rect: [number, number, number, number];
  absRect: [number, number, number, number];
  fill: string;
  backgroundImage: string;
  borderColor: string;
  borderWidths: [number, number, number, number];
  radius: number;
  shadows: ProbeShadow[];
  color: string;
  fontFamily: string;
  fontSize: number;
  fontWeight: number;
  lineHeight: number;
  opacity: number;
  cursor: string;
  focusVisible: boolean;
  focused: boolean;
  outline: string;
  isPortal: boolean;
  disabled: boolean;
  scrollTop: number;
}

export interface ProbePayload {
  rootRect: [number, number, number, number];
  scrollTop: number;
  elements: ProbeElement[];
}

export function cssColorToHex8(raw: string): string {
  if (!raw || raw === 'none' || raw === 'transparent') return '#00000000';
  const m = raw.match(/rgba?\(\s*([\d.]+)\s*[,\s]\s*([\d.]+)\s*[,\s]\s*([\d.]+)(?:\s*[,/]\s*([\d.]+))?\s*\)/i);
  if (!m) return '#00000000';
  const r = Math.max(0, Math.min(255, Math.round(Number(m[1]))));
  const g = Math.max(0, Math.min(255, Math.round(Number(m[2]))));
  const b = Math.max(0, Math.min(255, Math.round(Number(m[3]))));
  const a = m[4] !== undefined ? Math.max(0, Math.min(255, Math.round(Number(m[4]) * 255))) : 255;
  const h = (n: number) => n.toString(16).padStart(2, '0');
  return `#${h(r)}${h(g)}${h(b)}${h(a)}`;
}

export function parseBoxShadow(raw: string): ProbeShadow[] {
  if (!raw || raw === 'none') return [];
  const parts: string[] = [];
  let depth = 0;
  let start = 0;
  for (let i = 0; i < raw.length; i++) {
    const ch = raw[i];
    if (ch === '(') depth++;
    else if (ch === ')') depth = Math.max(0, depth - 1);
    else if (ch === ',' && depth === 0) {
      parts.push(raw.slice(start, i).trim());
      start = i + 1;
    }
  }
  parts.push(raw.slice(start).trim());

  const out: ProbeShadow[] = [];
  for (const part of parts) {
    if (!part) continue;
    const colorMatch = part.match(/rgba?\([^)]+\)/i);
    const color = colorMatch ? cssColorToHex8(colorMatch[0]) : '#000000ff';
    const inset = /\binset\b/i.test(part);
    const rest = part.replace(/rgba?\([^)]+\)/gi, '').replace(/\binset\b/gi, '').trim();
    const nums = rest
      .split(/\s+/)
      .filter(Boolean)
      .map((tok) => parseFloat(tok))
      .filter((n) => Number.isFinite(n));
    out.push({
      x: nums[0] ?? 0,
      y: nums[1] ?? 0,
      blur: nums[2] ?? 0,
      spread: nums[3] ?? 0,
      color,
      inset,
    });
  }
  return out;
}

function inferRole(el: Element, cs: CSSStyleDeclaration): string {
  const explicit = el.getAttribute('role');
  if (explicit) return explicit;
  const tag = el.tagName.toLowerCase();
  if (tag === 'button') return 'button';
  if (tag === 'a' && el.hasAttribute('href')) return 'link';
  if (tag === 'input') {
    const ty = (el as HTMLInputElement).type;
    if (ty === 'checkbox') return 'checkbox';
    if (ty === 'radio') return 'radio';
    return 'text-input';
  }
  if (tag === 'textarea') return 'text-input';
  if (tag === 'svg') return 'icon';
  const cls = typeof el.className === 'string' ? el.className : '';
  if (cls.includes('ant-wave')) return 'wave';
  if (cls.includes('ant-anchor-ink') || cls.includes('ant-tabs-ink-bar')) return 'indicator';
  if (cls.includes('ant-spin-dot')) return 'spin';
  if (cs.cursor === 'pointer' && cls.includes('ant-')) return 'interactive';
  return 'group';
}

function directText(el: Element): string {
  const txt = (el as HTMLElement).innerText ?? el.textContent ?? '';
  return txt.replace(/\s+/g, ' ').trim();
}

function isVisible(el: Element, cs: CSSStyleDeclaration): boolean {
  if (cs.display === 'none' || cs.visibility === 'hidden' || Number(cs.opacity) === 0) {
    return false;
  }
  const r = el.getBoundingClientRect();
  return r.width > 0.2 && r.height > 0.2;
}

function primaryBorder(cs: CSSStyleDeclaration): [string, [number, number, number, number]] {
  const bw: [number, number, number, number] = [
    parseFloat(cs.borderTopWidth) || 0,
    parseFloat(cs.borderRightWidth) || 0,
    parseFloat(cs.borderBottomWidth) || 0,
    parseFloat(cs.borderLeftWidth) || 0,
  ];
  const colors = [
    cs.borderTopColor,
    cs.borderRightColor,
    cs.borderBottomColor,
    cs.borderLeftColor,
  ];
  for (let i = 0; i < 4; i++) {
    if (bw[i] > 0) {
      return [cssColorToHex8(colors[i]), bw];
    }
  }
  return ['#00000000', bw];
}

export function runProbe(): ProbePayload {
  const root = document.getElementById('parity-root') ?? document.body;
  const rBox = root.getBoundingClientRect();
  const rootRect: [number, number, number, number] = [rBox.left, rBox.top, rBox.width, rBox.height];

  const portalContainers = Array.from(document.body.children).filter(
    (ch) => ch.id !== 'root' && ch.tagName.toLowerCase() !== 'script' && ch.tagName.toLowerCase() !== 'style',
  );

  const elements: ProbeElement[] = [];
  let counter = 0;

  const visitContainer = (container: Element, isPortal: boolean) => {
    const walk = (el: Element) => {
      const cs = getComputedStyle(el);
      if (!isVisible(el, cs)) return;

      const box = el.getBoundingClientRect();
      const [borderColor, borderWidths] = primaryBorder(cs);
      const role = inferRole(el, cs);
      const cls = typeof el.className === 'string' ? el.className : '';
      const hasAntRole = cls.includes('ant-') || el.hasAttribute('role') || ['button', 'a', 'input', 'textarea', 'svg', 'span'].includes(el.tagName.toLowerCase());
      const hasInk = borderWidths.some((w) => w > 0) || cssColorToHex8(cs.backgroundColor) !== '#00000000' || cs.boxShadow !== 'none';

      if (hasAntRole || hasInk) {
        let focusVisible = false;
        try {
          focusVisible = el.matches(':focus-visible');
        } catch {
          focusVisible = false;
        }
        const focused = document.activeElement === el;
        const lh = parseFloat(cs.lineHeight);
        const fs = parseFloat(cs.fontSize) || 14;
        const ariaLabel = el.getAttribute('aria-label') ?? '';
        const textVal = directText(el);
        const disabled =
          (el as HTMLButtonElement | HTMLInputElement).disabled === true ||
          el.getAttribute('aria-disabled') === 'true' ||
          el.hasAttribute('disabled') ||
          Boolean(el.closest('[disabled], [aria-disabled="true"]'));
        const idx = counter++;

        elements.push({
          id: el.id || `${role}-${idx}`,
          tag: el.tagName.toLowerCase(),
          role,
          name: ariaLabel || textVal,
          text: textVal,
          rect: [
            Number((box.left - rootRect[0]).toFixed(2)),
            Number((box.top - rootRect[1]).toFixed(2)),
            Number(box.width.toFixed(2)),
            Number(box.height.toFixed(2)),
          ],
          absRect: [
            Number(box.left.toFixed(2)),
            Number(box.top.toFixed(2)),
            Number(box.width.toFixed(2)),
            Number(box.height.toFixed(2)),
          ],
          fill: cssColorToHex8(cs.backgroundColor),
          backgroundImage: cs.backgroundImage !== 'none' ? cs.backgroundImage : '',
          borderColor,
          borderWidths,
          radius: parseFloat(cs.borderTopLeftRadius) || 0,
          shadows: parseBoxShadow(cs.boxShadow),
          color: cssColorToHex8(cs.color),
          fontFamily: cs.fontFamily,
          fontSize: Number(fs.toFixed(2)),
          fontWeight: Number(cs.fontWeight) || 400,
          lineHeight: Number((Number.isFinite(lh) ? lh : fs * 1.5).toFixed(2)),
          opacity: Number(cs.opacity) || 1,
          cursor: cs.cursor,
          focusVisible,
          focused,
          outline: cs.outlineWidth !== '0px' && cs.outlineStyle !== 'none' ? `${cs.outlineWidth} ${cs.outlineStyle} ${cssColorToHex8(cs.outlineColor)}` : '',
          isPortal,
          disabled,
          scrollTop: (el as HTMLElement).scrollTop || 0,
        });
      }

      if (el.tagName.toLowerCase() !== 'svg') {
        for (const child of Array.from(el.children)) {
          walk(child);
        }
      }
    };
    walk(container);
  };

  visitContainer(root, false);
  for (const portal of portalContainers) {
    visitContainer(portal, true);
  }

  const scroller = document.getElementById('parity-iframe-box') ?? root;
  return {
    rootRect,
    scrollTop: scroller.scrollTop || window.scrollY || 0,
    elements,
  };
}
