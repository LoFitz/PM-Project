-- Projects table
CREATE TABLE IF NOT EXISTS projects (
    id TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    title TEXT NOT NULL,
    description TEXT,
    status TEXT NOT NULL DEFAULT 'active'
        CHECK(status IN ('active', 'on_hold', 'completed', 'archived')),
    priority INTEGER DEFAULT 0,
    start_date TEXT,
    due_date TEXT,
    completed_date TEXT,
    color TEXT,
    icon TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    deleted_at TEXT
);

-- Tasks table
CREATE TABLE IF NOT EXISTS tasks (
    id TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    parent_task_id TEXT REFERENCES tasks(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    description TEXT,
    status TEXT NOT NULL DEFAULT 'todo'
        CHECK(status IN ('todo', 'in_progress', 'blocked', 'completed', 'cancelled')),
    priority INTEGER DEFAULT 0,
    due_date TEXT,
    start_date TEXT,
    completed_date TEXT,
    estimated_minutes INTEGER,
    position REAL NOT NULL DEFAULT 0,
    is_milestone BOOLEAN DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    deleted_at TEXT
);

-- Task dependencies
CREATE TABLE IF NOT EXISTS task_dependencies (
    id TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    task_id TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    depends_on_task_id TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    dependency_type TEXT DEFAULT 'finish_to_start'
        CHECK(dependency_type IN ('finish_to_start', 'start_to_start',
                                   'finish_to_finish', 'start_to_finish')),
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE(task_id, depends_on_task_id)
);

-- Notes table
CREATE TABLE IF NOT EXISTS notes (
    id TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    project_id TEXT REFERENCES projects(id) ON DELETE CASCADE,
    task_id TEXT REFERENCES tasks(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    content TEXT NOT NULL,
    content_text TEXT,
    is_pinned BOOLEAN DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    deleted_at TEXT
);

-- Time entries table
CREATE TABLE IF NOT EXISTS time_entries (
    id TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    task_id TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    description TEXT,
    start_time TEXT NOT NULL,
    end_time TEXT,
    duration_seconds INTEGER,
    is_billable BOOLEAN DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    deleted_at TEXT
);

-- Tags table
CREATE TABLE IF NOT EXISTS tags (
    id TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    name TEXT NOT NULL UNIQUE,
    color TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Project tags junction table
CREATE TABLE IF NOT EXISTS project_tags (
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    tag_id TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (project_id, tag_id)
);

-- Task tags junction table
CREATE TABLE IF NOT EXISTS task_tags (
    task_id TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    tag_id TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (task_id, tag_id)
);

-- Note tags junction table
CREATE TABLE IF NOT EXISTS note_tags (
    note_id TEXT NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
    tag_id TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (note_id, tag_id)
);

-- Full-text search index
CREATE VIRTUAL TABLE IF NOT EXISTS search_index USING fts5(
    entity_type,
    entity_id UNINDEXED,
    title,
    content,
    tags,
    tokenize='porter unicode61'
);

-- Indexes for better query performance
CREATE INDEX IF NOT EXISTS idx_projects_status ON projects(status) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_projects_created ON projects(created_at) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_tasks_project ON tasks(project_id) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_tasks_status ON tasks(status) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_tasks_parent ON tasks(parent_task_id) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_tasks_position ON tasks(project_id, position) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_time_entries_task ON time_entries(task_id) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_time_entries_project ON time_entries(project_id) WHERE deleted_at IS NULL;

-- Triggers to auto-update search index

-- Projects search triggers
CREATE TRIGGER IF NOT EXISTS projects_search_insert AFTER INSERT ON projects
BEGIN
    INSERT INTO search_index(entity_type, entity_id, title, content)
    VALUES ('project', NEW.id, NEW.title, COALESCE(NEW.description, ''));
END;

CREATE TRIGGER IF NOT EXISTS projects_search_update AFTER UPDATE ON projects
BEGIN
    DELETE FROM search_index WHERE entity_type = 'project' AND entity_id = OLD.id;
    INSERT INTO search_index(entity_type, entity_id, title, content)
    VALUES ('project', NEW.id, NEW.title, COALESCE(NEW.description, ''));
END;

CREATE TRIGGER IF NOT EXISTS projects_search_delete AFTER DELETE ON projects
BEGIN
    DELETE FROM search_index WHERE entity_type = 'project' AND entity_id = OLD.id;
END;

-- Tasks search triggers
CREATE TRIGGER IF NOT EXISTS tasks_search_insert AFTER INSERT ON tasks
BEGIN
    INSERT INTO search_index(entity_type, entity_id, title, content)
    VALUES ('task', NEW.id, NEW.title, COALESCE(NEW.description, ''));
END;

CREATE TRIGGER IF NOT EXISTS tasks_search_update AFTER UPDATE ON tasks
BEGIN
    DELETE FROM search_index WHERE entity_type = 'task' AND entity_id = OLD.id;
    INSERT INTO search_index(entity_type, entity_id, title, content)
    VALUES ('task', NEW.id, NEW.title, COALESCE(NEW.description, ''));
END;

CREATE TRIGGER IF NOT EXISTS tasks_search_delete AFTER DELETE ON tasks
BEGIN
    DELETE FROM search_index WHERE entity_type = 'task' AND entity_id = OLD.id;
END;

-- Notes search triggers
CREATE TRIGGER IF NOT EXISTS notes_search_insert AFTER INSERT ON notes
BEGIN
    INSERT INTO search_index(entity_type, entity_id, title, content)
    VALUES ('note', NEW.id, NEW.title, COALESCE(NEW.content_text, ''));
END;

CREATE TRIGGER IF NOT EXISTS notes_search_update AFTER UPDATE ON notes
BEGIN
    DELETE FROM search_index WHERE entity_type = 'note' AND entity_id = OLD.id;
    INSERT INTO search_index(entity_type, entity_id, title, content)
    VALUES ('note', NEW.id, NEW.title, COALESCE(NEW.content_text, ''));
END;

CREATE TRIGGER IF NOT EXISTS notes_search_delete AFTER DELETE ON notes
BEGIN
    DELETE FROM search_index WHERE entity_type = 'note' AND entity_id = OLD.id;
END;

-- Update timestamps triggers
CREATE TRIGGER IF NOT EXISTS projects_update_timestamp AFTER UPDATE ON projects
BEGIN
    UPDATE projects SET updated_at = datetime('now') WHERE id = NEW.id;
END;

CREATE TRIGGER IF NOT EXISTS tasks_update_timestamp AFTER UPDATE ON tasks
BEGIN
    UPDATE tasks SET updated_at = datetime('now') WHERE id = NEW.id;
END;

CREATE TRIGGER IF NOT EXISTS notes_update_timestamp AFTER UPDATE ON notes
BEGIN
    UPDATE notes SET updated_at = datetime('now') WHERE id = NEW.id;
END;

CREATE TRIGGER IF NOT EXISTS time_entries_update_timestamp AFTER UPDATE ON time_entries
BEGIN
    UPDATE time_entries SET updated_at = datetime('now') WHERE id = NEW.id;
END;
