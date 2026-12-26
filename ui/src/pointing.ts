/** How much bigger everything in an element is drawn, by itself and by all it is in. */
const zoomOf = (element: Element | null): number =>
  element ? (Number(getComputedStyle(element).zoom) || 1) * zoomOf(element.parentElement) : 1;

type Pointing = Pick<PointerEvent, 'offsetX' | 'offsetY'> & { readonly currentTarget: HTMLElement };

/**
 * Where in an element a finger is, from 0 to 1 to the right and down.
 *
 * With zoom, browsers do not agree. Chrome counts both the finger and the size of the element before
 * the zoom. WebKit, on Linux and the deck, counts the finger after it. There the measured box is also
 * the one without zoom, and that tells them apart.
 */
export const placeIn = ({ currentTarget: element, offsetX, offsetY }: Pointing) => {
  const { offsetWidth, offsetHeight } = element;
  const drawn = element.getBoundingClientRect().width / offsetWidth;
  const scale = zoomOf(element) / drawn;
  return { right: offsetX / (offsetWidth * scale), down: offsetY / (offsetHeight * scale) };
};
