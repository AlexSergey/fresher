import { globSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { describe, expect, it } from 'vitest';

// Styles outside the token files use only semantic tokens, so a theme that redefines them reaches every place
// (docs/architecture/README.md, "Themes"). Raw colours are checked by contrast.test.ts.

const tokensFolder = import.meta.dirname;
const sourceFolder = path.join(tokensFolder, '..', '..');

const withoutComments = (css: string): string =>
  css.replaceAll(/\/\*[\s\S]*?\*\//gu, (comment) => comment.replaceAll(/[^\n]/gu, ' '));

const paletteNames = (css: string): ReadonlySet<string> =>
  new Set([...withoutComments(css).matchAll(/(--[\w-]+):/gu)].map(([, name]) => name ?? ''));

// The lines that read a palette token or write a radius in pixels, as `file:line`.
const misusesIn = (file: string, css: string, palette: ReadonlySet<string>): readonly string[] =>
  withoutComments(css)
    .split('\n')
    .flatMap((line, index) => {
      const readsPalette = [...line.matchAll(/var\((--[\w-]+)/gu)].some(([, name]) => palette.has(name ?? ''));
      const rawRadius = /radius[\w-]*:[^;{}]*\dpx/u.test(line);

      return readsPalette || rawRadius ? [`${file}:${index + 1}`] : [];
    });

const PALETTE = paletteNames(':root {\n  --gray-950: #101114;\n  /* --iris-500: #fff; */\n}');

describe('the use of the tokens', () => {
  describe('negative cases', () => {
    it('refuses a palette token read by a component', () => {
      expect(
        misusesIn('a.css', '.a {\n  color: var(--text-primary);\n  stop-color: var(--gray-950);\n}', PALETTE),
      ).toStrictEqual(['a.css:3']);
    });

    it('refuses a radius written in pixels', () => {
      expect(
        misusesIn('a.css', '.a {\n  border-radius: 18px;\n  border-top-left-radius: 0 6px;\n}', PALETTE),
      ).toStrictEqual(['a.css:2', 'a.css:3']);
    });
  });

  describe('positive cases', () => {
    it('takes palette names from declarations only, never from comments', () => {
      expect([...PALETTE]).toStrictEqual(['--gray-950']);
    });

    it('allows semantic tokens and radii without pixels', () => {
      expect(
        misusesIn(
          'a.css',
          '.a {\n  border-radius: var(--radius-card);\n  border-radius: inherit;\n  border-radius: 0;\n  width: 18px;\n}',
          PALETTE,
        ),
      ).toStrictEqual([]);
    });

    it('uses only semantic tokens in every style outside the token files', () => {
      const palette = paletteNames(readFileSync(path.join(tokensFolder, 'primitive.css'), 'utf8'));
      const styles = globSync('**/*.css', { cwd: sourceFolder }).filter(
        (file) => !file.startsWith(`design${path.sep}tokens${path.sep}`),
      );

      expect(palette.size).toBeGreaterThan(0);
      expect(styles.length).toBeGreaterThan(0);
      expect(
        styles.flatMap((file) => misusesIn(file, readFileSync(path.join(sourceFolder, file), 'utf8'), palette)),
      ).toStrictEqual([]);
    });
  });
});
