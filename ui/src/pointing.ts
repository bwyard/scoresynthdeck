/** How much bigger everything in an element is drawn, by itself and by all it is in. */
const drawnBy = (how: 'zoom' | 'scale', element: Element | null): number =>
  element ? (Number(getComputedStyle(element)[how]) || 1) * drawnBy(how, element.parentElement) : 1;

type Pointing = Pick<PointerEvent, 'offsetX' | 'offsetY'> & { readonly currentTarget: HTMLElement };

/**
 * How large an element is for a finger. With zoom, the browsers count the finger after the zoom, and the
 * size of the element before it. The measured box is not used: WebKit, on Linux and the deck, gives it
 * without the zoom, and Edge with it.
 */
export const sizeOf = (element: HTMLElement) => {
  const zoom = drawnBy('zoom', element);
  return { width: element.offsetWidth * zoom, height: element.offsetHeight * zoom };
};

/** How many pixels of the window an element takes. */
export const shownSizeOf = (element: HTMLElement) => {
  const { width, height } = sizeOf(element);
  const scale = drawnBy('scale', element);
  return { width: width * scale, height: height * scale };
};

/** Where in an element a finger is, from 0 to 1 to the right and down. */
export const placeIn = ({ currentTarget, offsetX, offsetY }: Pointing) => {
  const { width, height } = sizeOf(currentTarget);
  return { right: offsetX / width, down: offsetY / height };
};

/** Tells the fingers apart that are down at the same time, and from the keys of a computer. */
export const finger = (event: PointerEvent) => `p${String(event.pointerId)}`;
