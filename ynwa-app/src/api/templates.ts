import { invoke } from '@tauri-apps/api/core';
import type { TaskTemplate } from './types';

export async function listTemplates(): Promise<TaskTemplate[]> {
  return invoke<TaskTemplate[]>('list_templates');
}
