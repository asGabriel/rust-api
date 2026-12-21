CREATE TABLE finance.balance_check (
    id UUID PRIMARY KEY,
    client_id UUID NOT NULL,
    amount DECIMAL(10, 2) NOT NULL,
    check_date DATE NOT NULL,
    created_at TIMESTAMP NOT NULL,
    deleted_by JSONB NULL
);

CREATE INDEX idx_finance_balance_check_client_latest_active
    ON finance.balance_check(client_id, check_date DESC, created_at DESC)
    WHERE deleted_by IS NULL;
