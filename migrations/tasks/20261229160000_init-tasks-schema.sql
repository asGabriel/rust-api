CREATE SCHEMA IF NOT EXISTS tasks;

CREATE TABLE tasks.list (
    id UUID PRIMARY KEY,
    client_id UUID NOT NULL,
    name TEXT NOT NULL,
    is_default BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMP NOT NULL,
    updated_at TIMESTAMP NULL
);

CREATE UNIQUE INDEX idx_tasks_list_client_name ON tasks.list(client_id, LOWER(name));

-- At most one default list per client: it is created on demand, so concurrent
-- first accesses rely on this index to not create two.
CREATE UNIQUE INDEX idx_tasks_list_client_default ON tasks.list(client_id) WHERE is_default;

-- A NULL completed_at means the task is pending. created_by has no foreign key
-- on purpose: revoking someone's access deletes the user, but not their tasks.
CREATE TABLE tasks.task (
    id UUID PRIMARY KEY,
    client_id UUID NOT NULL,
    list_id UUID NOT NULL REFERENCES tasks.list(id),
    name TEXT NOT NULL,
    note TEXT NULL,
    due_date DATE NULL,
    created_by UUID NOT NULL,
    completed_at TIMESTAMP NULL,
    created_at TIMESTAMP NOT NULL,
    updated_at TIMESTAMP NULL
);

CREATE INDEX idx_tasks_task_client_id ON tasks.task(client_id);
CREATE INDEX idx_tasks_task_list_id ON tasks.task(list_id);
