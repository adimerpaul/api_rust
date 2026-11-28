-- Como la tabla audits de laravel-auditing
CREATE TABLE IF NOT EXISTS audits (
    id           BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    usuario_id   BIGINT UNSIGNED NULL,     -- quién lo hizo
    evento       VARCHAR(50) NOT NULL,     -- created, deleted, restored, login, logout...
    tabla        VARCHAR(100) NOT NULL,    -- sobre qué tabla
    registro_id  BIGINT UNSIGNED NULL,     -- sobre qué registro
    old_values   TEXT NULL,                -- valores antes (JSON)
    new_values   TEXT NULL,                -- valores después (JSON)
    url          VARCHAR(255) NOT NULL,
    ip           VARCHAR(45) NOT NULL,
    user_agent   VARCHAR(255) NOT NULL,
    created_at   DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
);
