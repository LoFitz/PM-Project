import { Link } from 'react-router-dom';
import { useProjects } from '../features/projects/hooks/useProjects';
import './Sidebar.css';

export function Sidebar() {
  const { data: projects = [], isLoading } = useProjects();

  return (
    <aside className="sidebar">
      <div className="sidebar-header">
        <h1>PM Project</h1>
      </div>

      <nav className="sidebar-nav">
        <div className="nav-section">
          <h3>Projects</h3>
          {isLoading ? (
            <div className="loading">Loading...</div>
          ) : (
            <ul className="project-list">
              {projects.map((project) => (
                <li key={project.id}>
                  <Link to={`/projects/${project.id}`} className="project-link">
                    <span className="project-icon">{project.icon || '📁'}</span>
                    <span className="project-title">{project.title}</span>
                  </Link>
                </li>
              ))}
            </ul>
          )}
        </div>
      </nav>
    </aside>
  );
}
