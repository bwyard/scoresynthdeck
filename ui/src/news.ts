/** What was said last. Every time it is a new one, also with the same words. */
export type Said = {
  readonly text: string;
  /** What went on already when it was said. */
  readonly during?: string | undefined;
};
/** What the screen tells: what goes on until it is over, and what was said last. */
export type News = { readonly said: Said; readonly lasting?: string | undefined };

const together = (lasting: string, text: string) =>
  text && !/[.!?]$/.test(lasting) ? `${lasting}. ${text}` : `${lasting} ${text}`.trim();

type Beside = {
  /** What was said before this page opened, which is no news here. */
  readonly before?: Said;
  /** What comes next, while there is no news. */
  readonly next?: string;
};
/** What goes on comes first. What was said before it began makes room for it. */
export const newsText = ({ said, lasting }: News, { before, next = '' }: Beside = {}) => {
  const isNews = said !== before && (lasting === undefined || said.during === lasting);
  const text = isNews ? said.text : next;
  return lasting === undefined ? text : together(lasting, text);
};
