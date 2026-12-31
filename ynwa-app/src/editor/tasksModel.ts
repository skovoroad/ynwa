import type {
  HandlerId,
  PlayerTasks,
  Task,
  TaskGroup,
  TaskTemplate,
  TeamDetails,
} from '../api/types';
import { cloneTeam } from './session';

export interface HandlerEntry {
  id: HandlerId;
  group: TaskGroup;
}

export const HANDLERS: readonly HandlerEntry[] = [
  { id: 'i_have_ball', group: 'play' },
  { id: 'ball_is_free', group: 'play' },
  { id: 'team_has_ball', group: 'play' },
  { id: 'opponent_has_ball', group: 'play' },
  { id: 'i_have_set_piece', group: 'setpiece' },
  { id: 'team_has_set_piece', group: 'setpiece' },
  { id: 'opponent_has_set_piece', group: 'setpiece' },
];

export type DescriptionPart =
  | { kind: 'text'; text: string }
  | { kind: 'param'; name: string; defaultValue: string }
  | { kind: 'ref'; name: string };

export interface TemplateParam {
  name: string;
  defaultValue: string;
}

function isAsciiWhitespace(ch: string | undefined): boolean {
  return (
    ch === ' ' || ch === '\t' || ch === '\n' || ch === '\r' || ch === '\f'
  );
}

function trimStartAsciiWhitespace(text: string): string {
  let index = 0;
  while (index < text.length && isAsciiWhitespace(text[index])) {
    index += 1;
  }
  return text.slice(index);
}

function identifierLength(text: string): number {
  if (text.length === 0) {
    return 0;
  }
  const first = text[0];
  if (!(/[A-Za-z_]/.test(first))) {
    return 0;
  }
  let index = 1;
  while (index < text.length && /[A-Za-z0-9_]/.test(text[index])) {
    index += 1;
  }
  return index;
}

function parseParam(inner: string): TemplateParam | null {
  if (!inner.startsWith('let')) {
    return null;
  }
  const rest = inner.slice(3);
  if (rest.length === 0 || !isAsciiWhitespace(rest[0])) {
    return null;
  }
  const afterLet = trimStartAsciiWhitespace(rest);
  const nameLength = identifierLength(afterLet);
  if (nameLength === 0) {
    return null;
  }
  const name = afterLet.slice(0, nameLength);
  const afterIdent = trimStartAsciiWhitespace(afterLet.slice(nameLength));
  if (!afterIdent.startsWith('=')) {
    return null;
  }
  return { name, defaultValue: afterIdent.slice(1).trim() };
}

export function parseDescription(description: string): DescriptionPart[] {
  const parts: DescriptionPart[] = [];
  let text = '';
  let rest = description;

  const flushText = () => {
    if (text.length > 0) {
      parts.push({ kind: 'text', text });
      text = '';
    }
  };

  while (rest.length > 0) {
    const open = rest.indexOf('{');
    if (open === -1) {
      text += rest;
      break;
    }
    text += rest.slice(0, open);
    const afterOpen = rest.slice(open + 1);
    let nextClose = -1;
    let nextOpen = -1;
    for (let index = 0; index < afterOpen.length; index += 1) {
      const ch = afterOpen[index];
      if (ch === '}' && nextClose === -1) {
        nextClose = index;
      }
      if (ch === '{' && nextOpen === -1) {
        nextOpen = index;
      }
      if (nextClose !== -1 || nextOpen !== -1) {
        break;
      }
    }

    if (nextClose !== -1 && (nextOpen === -1 || nextClose < nextOpen)) {
      const inner = afterOpen.slice(0, nextClose);
      const trimmed = inner.trim();
      if (trimmed.length === 0) {
        text += `{${inner}}`;
      } else {
        const param = parseParam(trimmed);
        if (param) {
          flushText();
          parts.push({
            kind: 'param',
            name: param.name,
            defaultValue: param.defaultValue,
          });
        } else {
          flushText();
          parts.push({ kind: 'ref', name: trimmed });
        }
      }
      rest = afterOpen.slice(nextClose + 1);
    } else if (nextOpen !== -1) {
      text += `{${afterOpen.slice(0, nextOpen)}`;
      rest = afterOpen.slice(nextOpen);
    } else {
      text += `{${afterOpen}`;
      break;
    }
  }

  flushText();
  return parts;
}


export function parseDescriptionLines(
  description: string,
): DescriptionPart[][] {
  const parts = parseDescription(description.trim());
  const lines: DescriptionPart[][] = [[]];
  for (const part of parts) {
    if (part.kind !== 'text') {
      lines[lines.length - 1].push(part);
      continue;
    }
    const segments = part.text.split(/\r?\n/);
    segments.forEach((segment, index) => {
      if (index > 0) {
        lines.push([]);
      }
      if (segment.length > 0) {
        lines[lines.length - 1].push({ kind: 'text', text: segment });
      }
    });
  }
  return lines.filter(
    (line) =>
      line.length > 0 &&
      !(
        line.length === 1 &&
        line[0].kind === 'text' &&
        line[0].text.trim().length === 0
      ),
  );
}

export function extractParams(description: string): TemplateParam[] {
  return parseDescription(description)
    .filter(
      (part): part is Extract<DescriptionPart, { kind: 'param' }> =>
        part.kind === 'param',
    )
    .map((part) => ({ name: part.name, defaultValue: part.defaultValue }));
}

export function resolveParamValue(
  params: Record<string, string>,
  name: string,
  defaultValue: string,
): string {
  return params[name] ?? defaultValue;
}

export function expandTemplateSource(
  template: TaskTemplate,
  params: Record<string, string>,
): string {
  let source = '';
  for (const param of extractParams(template.description)) {
    const value = resolveParamValue(params, param.name, param.defaultValue);
    source += `let ${param.name} = ${value}\n`;
  }
  return source + template.code;
}

export function sortTemplatesByName(
  templates: readonly TaskTemplate[],
): TaskTemplate[] {
  return [...templates].sort(
    (left, right) =>
      left.name.localeCompare(right.name, 'ru') ||
      left.id.localeCompare(right.id),
  );
}

export function filterTemplatesForModal(
  templates: readonly TaskTemplate[],
  filter: TaskGroup | 'all',
  currentTemplateId?: string | null,
): TaskTemplate[] {
  return sortTemplatesByName(
    templates.filter(
      (template) =>
        filter === 'all' ||
        template.group === filter ||
        template.id === currentTemplateId,
    ),
  );
}

export function countTemplateUsages(
  team: TeamDetails,
  templateId: string,
): number {
  let count = 0;
  for (const player of team.players) {
    for (const handler of HANDLERS) {
      const task = player.tasks[handler.id];
      if (task.kind === 'template' && task.template_id === templateId) {
        count += 1;
      }
    }
  }
  return count;
}

export type TemplateNameError = 'blank' | 'duplicate';

export function validateTemplateName(
  name: string,
  templates: readonly TaskTemplate[],
  editingId?: string,
): TemplateNameError | null {
  const trimmed = name.trim();
  if (trimmed.length === 0) {
    return 'blank';
  }
  const normalized = trimmed.toLowerCase();
  const duplicate = templates.some(
    (template) =>
      template.id !== editingId &&
      template.name.trim().toLowerCase() === normalized,
  );
  return duplicate ? 'duplicate' : null;
}

export function upsertTemplate(
  templates: readonly TaskTemplate[],
  saved: TaskTemplate,
): TaskTemplate[] {
  const index = templates.findIndex((template) => template.id === saved.id);
  if (index === -1) {
    return [...templates, saved];
  }
  return templates.map((template, i) => (i === index ? saved : template));
}

export function applyTemplateSelection(
  current: Task,
  templateId: string,
): Task {
  if (current.kind === 'template' && current.template_id === templateId) {
    return current;
  }
  return { kind: 'template', template_id: templateId, params: {} };
}

export function findTemplate(
  templates: readonly TaskTemplate[],
  templateId: string,
): TaskTemplate | undefined {
  return templates.find((template) => template.id === templateId);
}

export function getTaskPreview(
  task: Task,
  templates: readonly TaskTemplate[],
  labels: {
    missingTemplate: (templateId: string) => string;
    codePrefix: string;
    empty: string;
  },
): string {
  if (task.kind === 'template') {
    const template = findTemplate(templates, task.template_id);
    return template
      ? template.name
      : labels.missingTemplate(task.template_id);
  }
  const firstLine =
    task.code
      .split(/\r?\n/)
      .map((line) => line.trim())
      .find((line) => line.length > 0) ?? labels.empty;
  return `${labels.codePrefix} ${firstLine}`;
}

export function getPlayerTask(
  tasks: PlayerTasks,
  handlerId: HandlerId,
): Task {
  return tasks[handlerId];
}

export function getTaskForPlayer(
  team: TeamDetails,
  playerNumber: number,
  handlerId: HandlerId,
): Task | undefined {
  const player = team.players.find(
    (candidate) => candidate.number === playerNumber,
  );
  return player ? player.tasks[handlerId] : undefined;
}

export function updateTaskParam(
  task: Task,
  name: string,
  value: string,
): Task {
  if (task.kind !== 'template') {
    return task;
  }
  return {
    ...task,
    params: { ...task.params, [name]: value },
  };
}

export function updatePlayerTask(
  team: TeamDetails,
  playerNumber: number,
  handlerId: HandlerId,
  task: Task,
): TeamDetails {
  const player = team.players.find(
    (candidate) => candidate.number === playerNumber,
  );
  if (!player || player.tasks[handlerId] === task) {
    return team;
  }
  const next = cloneTeam(team);
  const target = next.players.find(
    (candidate) => candidate.number === playerNumber,
  )!;
  target.tasks[handlerId] = task;
  return next;
}

export function handlersForGroup(group: TaskGroup): HandlerEntry[] {
  return HANDLERS.filter((handler) => handler.group === group);
}
