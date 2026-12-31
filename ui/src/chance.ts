/** The chance of a note that always plays, in percent. */
export const ALWAYS = 100;
export const chanceText = (chance: number) => `${String(chance)}%`;
/** Only what is not usual is said about a note. */
export const onlySometimes = (chance: number) => (chance === ALWAYS ? {} : { chance });
