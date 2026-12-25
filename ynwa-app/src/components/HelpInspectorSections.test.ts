import { fireEvent, render, screen, within } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { messages } from '../i18n';
import { parseInlineSegments } from '../i18n/docs/inlineText';
import type { HelpBlock, HelpSectionId } from '../i18n/docs/types';
import HelpInspectorSections from './HelpInspectorSections.svelte';

const docs = messages.editor.help;

function plainText(text: string): string {
  return parseInlineSegments(text)
    .map((segment) => segment.text)
    .join('');
}

function blocksOfKind<K extends HelpBlock['kind']>(
  group: (typeof docs)[number]['groups'][number],
  kind: K,
): Extract<HelpBlock, { kind: K }>[] {
  return group.blocks.filter(
    (block): block is Extract<HelpBlock, { kind: K }> => block.kind === kind,
  );
}

describe('HelpInspectorSections', () => {
  afterEach(() => {
    document.body.innerHTML = '';
  });

  it('renders stdlib then language sections with localized titles from messages.editor.help', () => {
    render(HelpInspectorSections);

    const sections = screen.getAllByTestId(/^inspector-help-section-/);
    expect(sections.map((section) => section.dataset.testid)).toEqual([
      'inspector-help-section-stdlib',
      'inspector-help-section-language',
    ]);
    const titles = screen.getAllByTestId(/^inspector-help-title-/);
    expect(titles.map((title) => title.textContent?.trim())).toEqual([
      docs[0].title,
      docs[1].title,
    ]);
    expect(docs.map((doc) => doc.title)).toEqual([
      'Справка::Библиотека',
      'Справка::FootballScript',
    ]);
  });

  it('renders both sections collapsed by default without search inputs or extra buttons', () => {
    render(HelpInspectorSections);

    for (const doc of docs) {
      const header = screen.getByTestId(`inspector-help-header-${doc.id}`);
      expect(header.getAttribute('aria-expanded')).toBe('false');
      expect(screen.queryByTestId(`inspector-help-body-${doc.id}`)).toBeNull();
    }

    expect(screen.getAllByRole('button')).toHaveLength(2);
    expect(document.body.querySelectorAll('input, textarea, select')).toHaveLength(0);
  });

  it('toggles sections independently with multi-open behavior', async () => {
    render(HelpInspectorSections);
    const stdlibHeader = screen.getByTestId('inspector-help-header-stdlib');
    const languageHeader = screen.getByTestId('inspector-help-header-language');

    await fireEvent.click(stdlibHeader);
    expect(stdlibHeader.getAttribute('aria-expanded')).toBe('true');
    expect(screen.getByTestId('inspector-help-body-stdlib')).toBeTruthy();
    expect(languageHeader.getAttribute('aria-expanded')).toBe('false');
    expect(screen.queryByTestId('inspector-help-body-language')).toBeNull();

    await fireEvent.click(languageHeader);
    expect(stdlibHeader.getAttribute('aria-expanded')).toBe('true');
    expect(languageHeader.getAttribute('aria-expanded')).toBe('true');
    expect(screen.getByTestId('inspector-help-body-stdlib')).toBeTruthy();
    expect(screen.getByTestId('inspector-help-body-language')).toBeTruthy();

    await fireEvent.click(stdlibHeader);
    expect(stdlibHeader.getAttribute('aria-expanded')).toBe('false');
    expect(screen.queryByTestId('inspector-help-body-stdlib')).toBeNull();
    expect(languageHeader.getAttribute('aria-expanded')).toBe('true');
    expect(screen.getByTestId('inspector-help-body-language')).toBeTruthy();

    await fireEvent.click(languageHeader);
    expect(languageHeader.getAttribute('aria-expanded')).toBe('false');
    expect(screen.queryByTestId('inspector-help-body-language')).toBeNull();
  });

  it('renders every block kind from messages.editor.help after expanding both sections', async () => {
    render(HelpInspectorSections);
    for (const doc of docs) {
      await fireEvent.click(screen.getByTestId(`inspector-help-header-${doc.id}`));
    }

    for (const doc of docs) {
      const body = screen.getByTestId(`inspector-help-body-${doc.id}`);
      const groups = within(body).getAllByTestId('inspector-help-group');
      expect(groups).toHaveLength(doc.groups.length);

      if (doc.intro) {
        expect(body.textContent).toContain(plainText(doc.intro));
      }

      for (const [groupIndex, group] of doc.groups.entries()) {
        const groupEl = groups[groupIndex];
        expect(
          within(groupEl).getByTestId('inspector-help-group-title').textContent?.trim(),
        ).toBe(group.title);
        if (group.intro) {
          expect(groupEl.textContent).toContain(plainText(group.intro));
        }

        const headings = blocksOfKind(group, 'heading');
        expect(within(groupEl).queryAllByTestId('inspector-help-heading').map(
          (el) => el.textContent?.trim(),
        )).toEqual(headings.map((block) => plainText(block.text)));

        const paragraphs = blocksOfKind(group, 'paragraph');
        expect(within(groupEl).queryAllByTestId('inspector-help-paragraph').map(
          (el) => el.textContent?.trim(),
        )).toEqual(paragraphs.map((block) => plainText(block.text)));

        const bulletLists = blocksOfKind(group, 'bullets');
        const bulletListEls = within(groupEl).queryAllByTestId('inspector-help-bullets');
        expect(bulletListEls).toHaveLength(bulletLists.length);
        for (const [listIndex, block] of bulletLists.entries()) {
          expect(
            within(bulletListEls[listIndex])
              .getAllByRole('listitem')
              .map((item) => item.textContent?.trim()),
          ).toEqual(block.items.map(plainText));
        }

        const entryBlocks = blocksOfKind(group, 'entries');
        const entryEls = within(groupEl).queryAllByTestId('inspector-help-entry');
        expect(entryEls).toHaveLength(
          entryBlocks.reduce((total, block) => total + block.items.length, 0),
        );
        let entryIndex = 0;
        for (const block of entryBlocks) {
          for (const item of block.items) {
            const entryEl = entryEls[entryIndex];
            expect(
              within(entryEl).getByTestId('inspector-help-entry-signature')
                .textContent?.trim(),
            ).toBe(item.signature);
            const metaEl = within(entryEl).queryByTestId(
              'inspector-help-entry-meta',
            );
            if (item.meta === undefined) {
              expect(metaEl).toBeNull();
            } else {
              expect(metaEl?.textContent?.trim()).toBe(plainText(item.meta));
            }
            expect(
              within(entryEl).getByTestId('inspector-help-entry-description')
                .textContent?.trim(),
            ).toBe(plainText(item.description));
            entryIndex += 1;
          }
        }

        const codeBlocks = blocksOfKind(group, 'code');
        const codeEls = within(groupEl).queryAllByTestId('inspector-help-code');
        expect(codeEls).toHaveLength(codeBlocks.length);
        for (const [codeIndex, block] of codeBlocks.entries()) {
          const pre = codeEls[codeIndex];
          expect(pre.tagName).toBe('PRE');
          const codeEl = pre.querySelector('code');
          expect(codeEl).not.toBeNull();
          expect(codeEl?.textContent).toBe(block.code);
        }
      }
    }

    expect(document.body.querySelectorAll('[data-testid="inspector-help-code"]').length)
      .toBeGreaterThan(0);
    expect(document.body.querySelectorAll('[data-testid="inspector-help-entry"]').length)
      .toBeGreaterThan(0);
  });

  it('supports controlled openIds and onToggle mode', async () => {
    const onToggle = vi.fn();
    const props = {
      openIds: ['language'] as readonly HelpSectionId[],
      onToggle,
    };
    const view = render(HelpInspectorSections, props);

    expect(
      screen.getByTestId('inspector-help-header-stdlib').getAttribute('aria-expanded'),
    ).toBe('false');
    expect(
      screen.getByTestId('inspector-help-header-language').getAttribute('aria-expanded'),
    ).toBe('true');
    expect(screen.getByTestId('inspector-help-body-language')).toBeTruthy();

    await fireEvent.click(screen.getByTestId('inspector-help-header-stdlib'));
    expect(onToggle).toHaveBeenCalledTimes(1);
    expect(onToggle).toHaveBeenLastCalledWith('stdlib');
    expect(
      screen.getByTestId('inspector-help-header-stdlib').getAttribute('aria-expanded'),
    ).toBe('false');

    await view.rerender({ ...props, openIds: ['language', 'stdlib'] });
    expect(
      screen.getByTestId('inspector-help-header-stdlib').getAttribute('aria-expanded'),
    ).toBe('true');
    expect(screen.getByTestId('inspector-help-body-stdlib')).toBeTruthy();

    await fireEvent.click(screen.getByTestId('inspector-help-header-language'));
    expect(onToggle).toHaveBeenCalledTimes(2);
    expect(onToggle).toHaveBeenLastCalledWith('language');

    await view.rerender({ ...props, openIds: ['stdlib'] });
    expect(
      screen.getByTestId('inspector-help-header-language').getAttribute('aria-expanded'),
    ).toBe('false');
    expect(screen.queryByTestId('inspector-help-body-language')).toBeNull();
    expect(
      screen.getByTestId('inspector-help-header-stdlib').getAttribute('aria-expanded'),
    ).toBe('true');
  });
});
