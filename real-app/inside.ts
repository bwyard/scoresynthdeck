/** These run inside the window. Each has to hold everything it uses. */

export type Place = 'window' | 'screen';
type Spot = { x: number; y: number } | { problem: string };

/** Where to press a button. `screen` is the deck's own screen, `window` is all around it. */
export const findSpot = (name: string, place: Place): Spot => {
  const nameOf = (button: Element) =>
    button.getAttribute('aria-label') ??
    [...button.childNodes]
      .filter(({ nodeName }) => !['KBD', 'SMALL'].includes(nodeName))
      .map(({ textContent }) => textContent)
      .join('')
      .trim()
      .replace(/\s+/g, ' ');
  const zoomOf = (part: Element | null): number =>
    part ? Number(getComputedStyle(part).zoom) * zoomOf(part.parentElement) : 1;

  const buttons = [...document.querySelectorAll('button')].filter(
    (button) => Boolean(button.closest('.device')) === (place === 'screen'),
  );
  const button = buttons.find((it) => nameOf(it) === name || nameOf(it).startsWith(`${name},`));
  if (!button) {
    return {
      problem: `no button "${name}" in the ${place}, only: ${buttons.map(nameOf).join(' | ')}`,
    };
  }
  button.scrollIntoView({ block: 'nearest' });
  const { x, y, width, height } = button.getBoundingClientRect();
  // WebKit gives the place before zooming, other engines the place after it.
  const spot = [zoomOf(button), 1]
    .map((zoom) => ({ x: (x + width / 2) * zoom, y: (y + height / 2) * zoom }))
    .find((it) => button.contains(document.elementFromPoint(it.x, it.y)));
  return spot ?? { problem: `"${name}" is behind something or outside the window` };
};

export const textOf = (selector: string) =>
  [...document.querySelectorAll(selector)].map(({ textContent }) =>
    textContent.replace(/\s+/g, ' ').trim(),
  );

/** All text on the deck's screen that is cut off, or that falls off its button or the screen. */
export const textThatDoesNotFit = () => {
  const screen = document.querySelector('.device');
  if (!screen) return ['there is no screen'];
  /** Letters have a little empty room above and below them, which may stick out. */
  const SPARE = 2;
  const scrolls = (part: Element | null): boolean =>
    part !== null &&
    part !== screen &&
    (['auto', 'scroll'].includes(getComputedStyle(part).overflowY) || scrolls(part.parentElement));
  const isCut = (part: Element) =>
    part.clientWidth > 0 &&
    (part.scrollWidth > part.clientWidth + 1 || part.scrollHeight > part.clientHeight + 1);
  const isOutside = (text: Node, box: Element) => {
    const range = document.createRange();
    range.selectNodeContents(text);
    const { left, right, top, bottom, width } = range.getBoundingClientRect();
    const edge = box.getBoundingClientRect();
    const isBeside = left < edge.left - 1 || right > edge.right + 1;
    const isAboveOrBelow = top < edge.top - SPARE || bottom > edge.bottom + SPARE;
    return width > 0 && (isBeside || isAboveOrBelow);
  };
  const mistakeOf = (part: Element, text: Node) => {
    const button = part.closest('button');
    if (button && isOutside(text, button)) return 'does not fit on its button';
    if (isCut(button ?? part)) return 'is cut off';
    return !scrolls(part) && isOutside(text, screen) ? 'falls off the screen' : '';
  };

  return [...screen.querySelectorAll(':not(select, option, style)')].flatMap((part) =>
    [...part.childNodes]
      .filter((node) => node.nodeType === Node.TEXT_NODE && node.textContent?.trim())
      .map((text) => ({ said: text.textContent?.trim() ?? '', mistake: mistakeOf(part, text) }))
      .filter(({ mistake }) => mistake)
      .map(({ said, mistake }) => `"${said}" ${mistake}`),
  );
};

/** How far the page and the deck's screen reach, next to the size of the window. */
export const sizes = () => {
  const { scrollWidth, scrollHeight } = document.documentElement;
  return {
    window: { width: innerWidth, height: innerHeight },
    page: { width: scrollWidth, height: scrollHeight },
  };
};
