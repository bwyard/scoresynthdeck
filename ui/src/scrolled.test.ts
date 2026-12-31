import { expect, it } from 'vitest';
import { tellScrolled } from './scrolled';

const listOf = (scrollHeight: number) => {
  const [around, list] = [document.createElement('div'), document.createElement('div')];
  Object.defineProperties(list, {
    clientHeight: { value: 100 },
    scrollHeight: { value: scrollHeight },
  });
  around.append(list);
  tellScrolled(around);
  return { list, told: (name: string) => around.style.getPropertyValue(name) };
};

it('tells which part of a list is seen', () => {
  const { list, told } = listOf(400);
  expect([told('--from'), told('--seen')]).toEqual(['0%', '25%']);
  list.scrollTop = 200;
  list.dispatchEvent(new Event('scroll'));
  expect(told('--from')).toBe('50%');
});

it('tells nothing of a list that is whole', () => {
  expect(listOf(100).told('--seen')).toBe('0%');
});
