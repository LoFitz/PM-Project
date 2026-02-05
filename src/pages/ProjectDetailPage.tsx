import { useState } from 'react';
import { useParams } from 'react-router-dom';
import { useProject } from '../features/projects/hooks/useProjects';
import { useTasks, useCreateTask, useUpdateTask } from '../features/tasks/hooks/useTasks';
import type { CreateTaskInput, Task } from '../shared/types';
import './ProjectDetailPage.css';

export function ProjectDetailPage() {
  const { id } = useParams<{ id: string }>();
  const { data: project, isLoading: projectLoading } = useProject(id!);
  const { data: tasks = [], isLoading: tasksLoading } = useTasks(id!);
  const createTaskMutation = useCreateTask();
  const updateTaskMutation = useUpdateTask();

  const [newTaskTitle, setNewTaskTitle] = useState('');
  const [isCreating, setIsCreating] = useState(false);

  const handleCreateTask = async () => {
    if (!newTaskTitle.trim() || !id) return;

    const input: CreateTaskInput = {
      project_id: id,
      title: newTaskTitle,
    };

    try {
      await createTaskMutation.mutateAsync(input);
      setNewTaskTitle('');
      setIsCreating(false);
    } catch (error) {
      console.error('Failed to create task:', error);
    }
  };

  const handleToggleTask = async (task: Task) => {
    const newStatus = task.status === 'completed' ? 'todo' : 'completed';
    try {
      await updateTaskMutation.mutateAsync({
        id: task.id,
        input: { status: newStatus },
      });
    } catch (error) {
      console.error('Failed to update task:', error);
    }
  };

  if (projectLoading || tasksLoading) {
    return <div className="page-loading">Loading...</div>;
  }

  if (!project) {
    return <div className="page-loading">Project not found</div>;
  }

  return (
    <div className="project-detail-page">
      <header className="project-header">
        <div className="project-title-section">
          <span className="project-icon">{project.icon || '📁'}</span>
          <div>
            <h1>{project.title}</h1>
            {project.description && <p>{project.description}</p>}
          </div>
        </div>
        <span className={`status-badge status-${project.status}`}>{project.status}</span>
      </header>

      <div className="tasks-section">
        <div className="section-header">
          <h2>Tasks</h2>
          <button onClick={() => setIsCreating(true)} className="btn-secondary">
            + Add Task
          </button>
        </div>

        {isCreating && (
          <div className="quick-add">
            <input
              type="text"
              placeholder="Task title..."
              value={newTaskTitle}
              onChange={(e) => setNewTaskTitle(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') handleCreateTask();
                if (e.key === 'Escape') setIsCreating(false);
              }}
              autoFocus
            />
            <button onClick={handleCreateTask}>Add</button>
            <button onClick={() => setIsCreating(false)}>Cancel</button>
          </div>
        )}

        <div className="task-list">
          {tasks.map((task) => (
            <div key={task.id} className={`task-item ${task.status}`}>
              <input
                type="checkbox"
                checked={task.status === 'completed'}
                onChange={() => handleToggleTask(task)}
              />
              <div className="task-content">
                <span className="task-title">{task.title}</span>
                {task.description && <span className="task-description">{task.description}</span>}
              </div>
              <span className={`task-status status-${task.status}`}>{task.status}</span>
            </div>
          ))}
        </div>

        {tasks.length === 0 && !isCreating && (
          <div className="empty-state">
            <p>No tasks yet. Add your first task to get started.</p>
          </div>
        )}
      </div>
    </div>
  );
}
