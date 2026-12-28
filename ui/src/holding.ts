/** From here on, a button that is still down was held and not tapped. In milliseconds. */
export const HOLD_MS = 500;

type Down<Name> = { readonly name: Name; readonly timer: ReturnType<typeof setTimeout> };

/** Tells a tap from a hold. Every press is one of the two and never both, and a hold counts once. */
export const createHolding = <Name>(onTap: (name: Name) => void, onHold: (name: Name) => void) => {
  /** Only while nobody knows yet which of the two it will be. */
  let down: Down<Name> | undefined;
  const forget = () => {
    clearTimeout(down?.timer);
    down = undefined;
  };
  const tapped = () => {
    const name = down?.name;
    forget();
    if (name !== undefined) onTap(name);
  };
  return {
    press: (name: Name) => {
      // Fast fingers press the next one before they let this one go.
      tapped();
      const timer = setTimeout(() => {
        down = undefined;
        onHold(name);
      }, HOLD_MS);
      down = { name, timer };
    },
    letGo: (name: Name) => {
      if (down?.name === name) tapped();
    },
    /** Something else is pressed that does not wait, so what is still down goes first. */
    finish: tapped,
    /** The finger went off the button, so it was neither. */
    forget,
  };
};
