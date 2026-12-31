export const ALWAYS = 100;
export const chanceText = (chance: number) => `${String(chance)}%`;
export const onlySometimes = (chance: number) => (chance === ALWAYS ? {} : { chance });
