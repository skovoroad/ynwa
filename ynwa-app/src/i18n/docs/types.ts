export type HelpSectionId = 'stdlib' | 'language';

export type HelpInlineSegment = {
  kind: 'text' | 'code' | 'strong';
  text: string;
};

export type HelpEntry = {
  signature: string;
  meta?: string;
  description: string;
};

export type HelpBlock =
  | { kind: 'heading'; text: string }
  | { kind: 'paragraph'; text: string }
  | { kind: 'bullets'; items: readonly string[] }
  | { kind: 'entries'; items: readonly HelpEntry[] }
  | { kind: 'code'; code: string };

export type HelpGroup = {
  title: string;
  intro?: string;
  blocks: readonly HelpBlock[];
};

export type HelpDocument = {
  id: HelpSectionId;
  title: string;
  intro?: string;
  groups: readonly HelpGroup[];
};
