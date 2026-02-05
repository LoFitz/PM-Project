import { useState } from 'react';
import { useProjects, useCreateProject } from '../features/projects/hooks/useProjects';
import type { CreateProjectInput } from '../shared/types';
import './ProjectsPage.css';

export function ProjectsPage() {
  const { data: projects = [], isLoading } = useProjects();
  const createProjectMutation = useCreateProject();
  const [isCreating, setIsCreating] = useState(false);
  const [newProject, setNewProject] = useState<CreateProjectInput>({
    title: '',
    description: '',
  });

  const handleCreate = async () => {
    if (!newProject.title.trim()) return;

    try {
      await createProjectMutation.mutateAsync(newProject);
      setNewProject({ title: '', description: '' });
      setIsCreating(false);
    } catch (error) {
      console.error('Failed to create project:', error);
    }
  };

  if (isLoading) {
    return <div className="page-loading">Loading projects...</div>;
  }

  return (
    <div className="projects-page">
      <header className="page-header">
        <h1>Projects</h1>
        <button onClick={() => setIsCreating(true)} className="btn-primary">
          + New Project
        </button>
      </header>

      {isCreating && (
        <div className="create-form">
          <h2>Create New Project</h2>
          <input
            type="text"
            placeholder="Project title"
            value={newProject.title}
            onChange={(e) => setNewProject({ ...newProject, title: e.target.value })}
            autoFocus
          />
          <textarea
            placeholder="Description (optional)"
            value={newProject.description || ''}
            onChange={(e) => setNewProject({ ...newProject, description: e.target.value })}
            rows={3}
          />
          <div className="form-actions">
            <button onClick={handleCreate} disabled={!newProject.title.trim()}>
              Create
            </button>
            <button onClick={() => setIsCreating(false)}>Cancel</button>
          </div>
        </div>
      )}

      <div className="projects-grid">
        {projects.map((project) => (
          <a key={project.id} href={`/projects/${project.id}`} className="project-card">
            <div className="project-card-icon">{project.icon || '📁'}</div>
            <h3>{project.title}</h3>
            {project.description && <p>{project.description}</p>}
            <div className="project-card-meta">
              <span className={`status-badge status-${project.status}`}>{project.status}</span>
              {project.due_date && <span className="due-date">Due: {project.due_date}</span>}
            </div>
          </a>
        ))}
      </div>

      {projects.length === 0 && !isCreating && (
        <div className="empty-state">
          <h2>No projects yet</h2>
          <p>Create your first project to get started</p>
        </div>
      )}
    </div>
  );
}
