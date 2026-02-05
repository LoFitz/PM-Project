export type ProjectStatus = 'active' | 'on_hold' | 'completed' | 'archived';

export type TaskStatus = 'todo' | 'in_progress' | 'blocked' | 'completed' | 'cancelled';

export interface Project {
  id: string;
  title: string;
  description?: string;
  status: ProjectStatus;
  priority: number;
  start_date?: string;
  due_date?: string;
  completed_date?: string;
  color?: string;
  icon?: string;
  created_at: string;
  updated_at: string;
}

export interface CreateProjectInput {
  title: string;
  description?: string;
  status?: ProjectStatus;
  priority?: number;
  start_date?: string;
  due_date?: string;
  color?: string;
  icon?: string;
}

export interface UpdateProjectInput {
  title?: string;
  description?: string;
  status?: ProjectStatus;
  priority?: number;
  start_date?: string;
  due_date?: string;
  completed_date?: string;
  color?: string;
  icon?: string;
}

export interface Task {
  id: string;
  project_id: string;
  parent_task_id?: string;
  title: string;
  description?: string;
  status: TaskStatus;
  priority: number;
  due_date?: string;
  start_date?: string;
  completed_date?: string;
  estimated_minutes?: number;
  position: number;
  is_milestone: boolean;
  created_at: string;
  updated_at: string;
}

export interface CreateTaskInput {
  project_id: string;
  parent_task_id?: string;
  title: string;
  description?: string;
  status?: TaskStatus;
  priority?: number;
  due_date?: string;
  start_date?: string;
  estimated_minutes?: number;
  is_milestone?: boolean;
}

export interface UpdateTaskInput {
  title?: string;
  description?: string;
  status?: TaskStatus;
  priority?: number;
  due_date?: string;
  start_date?: string;
  completed_date?: string;
  estimated_minutes?: number;
  position?: number;
  is_milestone?: boolean;
}

export interface SearchResult {
  entity_type: string;
  entity_id: string;
  title: string;
  content?: string;
  rank: number;
}
