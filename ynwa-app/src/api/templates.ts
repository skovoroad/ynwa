import { invoke } from '@tauri-apps/api/core';
import type {
  CheckTemplateRequest,
  CheckTemplateResult,
  SaveTemplateRequest,
  TaskTemplate,
} from './types';

export async function listTemplates(): Promise<TaskTemplate[]> {
  return invoke<TaskTemplate[]>('list_templates');
}

export async function checkTemplate(
  request: CheckTemplateRequest,
): Promise<CheckTemplateResult> {
  return invoke<CheckTemplateResult>('check_template', { request });
}

export async function saveTemplate(
  request: SaveTemplateRequest,
): Promise<TaskTemplate> {
  return invoke<TaskTemplate>('save_template', { request });
}
