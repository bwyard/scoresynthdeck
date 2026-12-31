import { percent } from './placing';

/** Tells the element around a list which part of it is seen, for a bar that lies over nothing. */
export const tellScrolled = (around: HTMLElement) => {
  const list = around.firstElementChild;
  if (!list) return undefined;
  const tell = () => {
    const { scrollTop, clientHeight, scrollHeight } = list;
    const isWhole = scrollHeight <= clientHeight + 1;
    around.style.setProperty('--from', isWhole ? '0%' : percent(scrollTop / scrollHeight));
    around.style.setProperty('--seen', isWhole ? '0%' : percent(clientHeight / scrollHeight));
  };
  const sizes = new ResizeObserver(tell);
  sizes.observe(list);
  const rows = new MutationObserver(tell);
  rows.observe(list, { childList: true });
  list.addEventListener('scroll', tell);
  tell();
  return () => {
    sizes.disconnect();
    rows.disconnect();
    list.removeEventListener('scroll', tell);
  };
};
