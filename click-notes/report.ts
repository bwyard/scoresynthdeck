/**
 * Reads the click notes of a test session, and prints what they say: `pnpm clicks <file>`.
 * The page Click notes in Settings shows where the file is.
 */
import { readFileSync } from 'node:fs';
import { readNotes, reportOf } from '../ui/src/click-report';

const [file] = process.argv.slice(2);
if (file) {
  console.log(reportOf(readNotes(readFileSync(file, 'utf8'))));
} else {
  console.error('Say which file: pnpm clicks <file>');
  process.exitCode = 1;
}
