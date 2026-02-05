import { invoke } from '@tauri-apps/api/core';
import type {
  Project,
  CreateProjectInput,
  UpdateProjectInput,
  Task,
  CreateTaskInput,
  UpdateTaskInput,
  SearchResult,
} from '../types';

// Projects
export async function getProjects(): Promise<Project[]> {
  return await invoke('get_projects');
}

export async function getProject(id: string): Promise<Project | null> {
  return await invoke('get_project', { id });
}

export async function createProject(input: CreateProjectInput): Promise<Project> {
  return await invoke('create_project', { input });
}

export async function updateProject(id: string, input: UpdateProjectInput): Promise<Project> {
  return await invoke('update_project', { id, input });
}

export async function deleteProject(id: string): Promise<void> {
  return await invoke('delete_project', { id });
}

// Tasks
export async function getTasks(projectId: string): Promise<Task[]> {
  return await invoke('get_tasks', { projectId });
}

export async function getTask(id: string): Promise<Task | null> {
  return await invoke('get_task', { id });
}

export async function createTask(input: CreateTaskInput): Promise<Task> {
  return await invoke('create_task', { input });
}

export async function updateTask(id: string, input: UpdateTaskInput): Promise<Task> {
  return await invoke('update_task', { id, input });
}

export async function deleteTask(id: string): Promise<void> {
  return await invoke('delete_task', { id });
}

// Search
export async function searchAll(query: string): Promise<SearchResult[]> {
  return await invoke('search_all', { query });
}
