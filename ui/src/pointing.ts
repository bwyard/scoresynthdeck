/** How much bigger everything in an element is drawn, by itself and by all it is in. */
const zoomOf = (element: Element | null): number =>
  element ? (Number(getComputedStyle(element).zoom) || 1) * zoomOf(element.parentElement) : 1;

type Pointing = Pick<PointerEvent, 'offsetX' | 'offsetY'> & { readonly currentTarget: HTMLElement };

/**
 * Where in an element a finger is, from 0 to 1 to the right and down.
 *
 * With zoom, the browsers count the finger after the zoom, and the size of the element before it. The
 * measured box is not used: WebKit, on Linux and the deck, gives it without the zoom, and Edge with it.
 */
export const placeIn = ({ currentTarget: element, offsetX, offsetY }: Pointing) => {
  const { offsetWidth, offsetHeight } = element;
  const scale = zoomOf(element);
  return { right: offsetX / (offsetWidth * scale), down: offsetY / (offsetHeight * scale) };
};
