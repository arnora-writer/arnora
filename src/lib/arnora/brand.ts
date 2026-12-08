/** Display name of this fork. Kindling's catalogs say "kindling"; the UI shows this. */
export const APP_NAME = "Arnora Writer";

// "kindling" or "Kindling" as a word, but not in file names, extensions or ids such as
// `.kindling-review`, `kindling-editorial` or `kindling:sync`.
const KINDLING_WORD = /(?<![\w.:/-])[Kk]indling(?![\w.:/-]*\w)/g;

/**
 * Replace Kindling's product name with Arnora Writer in interface copy.
 * Applied once to every catalog string before placeholders are filled, so the
 * upstream catalogs stay untouched and merge cleanly.
 */
export function brand(text: string): string {
  return text.replace(KINDLING_WORD, APP_NAME);
}
