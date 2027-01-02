# Tables for the first two adapters

These are the tables behind the storage port in [07-storage.md](07-storage.md), for PostgreSQL and for SQLite with or without SQLCipher. They live in the host application's own database, so that a change, its events and its entries are saved in one transaction. Another adapter may store the same things in its own way.

**None of this SQL has been run.** It is here to show the shape. [07-storage.md](07-storage.md#the-first-adapters-postgresql-sqlcipher-and-sqlite) names the versions.

## The tables

| Table | Holds | Can rows change? |
| --- | --- | --- |
| `ledger` | Each ledger's name, and the number of its last entry | Only the last number and "closed" |
| `entry` | A number and a fingerprint | Never |
| `entry_window` | The idempotency key, place, count and event seal | Can be deleted, once the event is gone |
| `event` | The event, its format, time saved, signatures and secret | Can be deleted. Saligan's own lasting events can't |
| `checkpoint` | The text of each checkpoint the server signed | Never |
| `checkpoint_signature` | Each signature line, from the server and the witnesses. One for each key | Never |
| `round_line` | Each line of each round, in the register | Never |
| `server_mark` | The random marks that help to find a copied server. They need a model first | Never |
| `owner_tag` | What opens an owner's tag, in the register | Can be deleted |

- **Why three tables for one entry.** What stays forever and what can be deleted are kept apart. So the table of entries can refuse every edit.
- **Which family belongs to whom** is in the host application's own private table, not here.
- **The outside list isn't in this database,** because a restore would take it back in time too.
- Hashes inside the tree can be computed again from the entries. An implementation may cache them in a table of its own.

## Saving a change

All of this is one transaction:

1. Lock the ledger's row and read its last number.
2. Look for the idempotency key in the whole family. If it is there, compare the events, save nothing and answer.
3. Read the signing policy that this ledger follows, and check the signatures.
4. Check that there is room and that the ledger isn't closed.
5. Give each event the next number, the time and a secret, and compute its seal and fingerprint. The secret is a new one, unless a person signed the change. Then every event of the change, signed or not, keeps the secret the server made for it before the person signed, because the signature covers them all.
6. Save the host application's own change, the events, the windows, the entries and the new last number.
7. Commit. Either all of it is kept, or nothing is.

| | PostgreSQL | SQLite and SQLCipher |
| --- | --- | --- |
| The lock | `SELECT ... FOR UPDATE` on the ledger's row, at isolation level `READ COMMITTED`, so that step 2 sees what the last holder saved | The host application starts its transaction with `BEGIN IMMEDIATE`, which locks the whole database for writing. The adapter checks that the lock is held, with [`sqlite3_txn_state`](https://www.sqlite.org/c3ref/txn_state.html), and refuses otherwise |
| Several ledgers at once | They don't wait for each other | One writer at a time |
| Safe on the disk | `fsync` and `full_page_writes` must be on, and `synchronous_commit` must not be off. The adapter checks the first two when it starts, and the last in every transaction, because a session can change it | `PRAGMA synchronous = EXTRA`, with the journal mode `WAL` or `DELETE`. The adapter checks both |

A database's own counter isn't used for entry numbers, because it can leave a gap when a transaction fails.

## PostgreSQL

```sql
CREATE SCHEMA saligan;

CREATE TABLE saligan.ledger (
    id          bigint  GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    name        text    NOT NULL UNIQUE CHECK (octet_length(name) BETWEEN 1 AND 255),
    family      bytea   NOT NULL CHECK (octet_length(family) = 16),
    history     bytea   NOT NULL CHECK (octet_length(history) = 16),
    kind        smallint NOT NULL CHECK (kind IN (1, 2)),       -- 1 ordinary, 2 register
    last_number bigint  NOT NULL DEFAULT 0 CHECK (last_number >= 0),  -- 0: named, not opened yet
    closed      boolean NOT NULL DEFAULT false,
    UNIQUE (id, family)
);
-- A family has at most one ledger in use.
CREATE UNIQUE INDEX one_open_ledger ON saligan.ledger (family)
    WHERE last_number > 0 AND NOT closed;

CREATE TABLE saligan.entry (
    ledger_id   bigint NOT NULL REFERENCES saligan.ledger (id),
    number      bigint NOT NULL CHECK (number > 0),
    fingerprint bytea  NOT NULL CHECK (octet_length(fingerprint) = 32),
    PRIMARY KEY (ledger_id, number)
);

CREATE TABLE saligan.entry_window (
    ledger_id       bigint  NOT NULL,
    number          bigint  NOT NULL,
    family          bytea   NOT NULL,
    idempotency_key bytea   CHECK (octet_length(idempotency_key) BETWEEN 1 AND 255),
    place           integer NOT NULL CHECK (place >= 1),
    events          integer NOT NULL CHECK (events BETWEEN place AND 65535),
    event_seal      bytea   NOT NULL CHECK (octet_length(event_seal) = 32),
    PRIMARY KEY (ledger_id, number),
    FOREIGN KEY (ledger_id, number) REFERENCES saligan.entry (ledger_id, number),
    FOREIGN KEY (ledger_id, family) REFERENCES saligan.ledger (id, family),
    UNIQUE (family, idempotency_key, place)
);

CREATE TABLE saligan.event (
    ledger_id  bigint  NOT NULL,
    number     bigint  NOT NULL,
    format     integer NOT NULL CHECK (format BETWEEN 1 AND 65535),
    saved_at   bigint  NOT NULL CHECK (saved_at > 0),   -- seconds since 1970
    signatures bytea   NOT NULL DEFAULT ''::bytea,
    body       bytea   NOT NULL,
    secret     bytea   NOT NULL CHECK (octet_length(secret) = 32),
    PRIMARY KEY (ledger_id, number),
    FOREIGN KEY (ledger_id, number) REFERENCES saligan.entry (ledger_id, number)
);

CREATE TABLE saligan.checkpoint (
    ledger_id bigint NOT NULL REFERENCES saligan.ledger (id),
    size      bigint NOT NULL CHECK (size > 0),
    root      bytea  NOT NULL CHECK (octet_length(root) = 32),
    PRIMARY KEY (ledger_id, size)
);

CREATE TABLE saligan.checkpoint_signature (
    ledger_id bigint NOT NULL,
    size      bigint NOT NULL,
    signer    text   NOT NULL,       -- the name on the signature line
    key_id    bytea  NOT NULL CHECK (octet_length(key_id) = 4),
    line      text   NOT NULL,       -- the whole line, as C2SP writes it
    PRIMARY KEY (ledger_id, size, signer, key_id),
    FOREIGN KEY (ledger_id, size) REFERENCES saligan.checkpoint (ledger_id, size)
);

CREATE TABLE saligan.round_line (
    register_id    bigint   NOT NULL REFERENCES saligan.ledger (id),
    round          bigint   NOT NULL CHECK (round > 0),
    ledger_number  bigint   NOT NULL CHECK (ledger_number > 0),
    size           bigint   NOT NULL CHECK (size >= 0),
    root           bytea    NOT NULL CHECK (octet_length(root) = 32),
    state          smallint NOT NULL CHECK (state BETWEEN 1 AND 5),  -- open, closed, not heard from, failed, not yet confirmed
    policy_version bigint   NOT NULL CHECK (policy_version BETWEEN 0 AND 4294967295),  -- 0: not opened yet
    PRIMARY KEY (register_id, round, ledger_number)
);

CREATE TABLE saligan.server_mark (
    history bytea NOT NULL CHECK (octet_length(history) = 16),
    mark    bytea NOT NULL CHECK (octet_length(mark) = 16),
    PRIMARY KEY (history, mark)
);

CREATE TABLE saligan.owner_tag (
    register_id   bigint NOT NULL REFERENCES saligan.ledger (id),
    ledger_number bigint NOT NULL CHECK (ledger_number > 0),
    owner_id      bytea  NOT NULL,
    secret        bytea  NOT NULL CHECK (octet_length(secret) = 32),
    PRIMARY KEY (register_id, ledger_number)
);
```

The rules that refuse edits are below. They don't check that numbers have no gaps, or that every entry got its event. Saligan's own rules do that when saving, and the checking tool does it later.

```sql
CREATE FUNCTION saligan.refuse() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% on % is refused: what is recorded never changes', TG_OP, TG_TABLE_NAME;
END
$$;

CREATE TRIGGER never_changes BEFORE UPDATE OR DELETE OR TRUNCATE ON saligan.entry
    FOR EACH STATEMENT EXECUTE FUNCTION saligan.refuse();
CREATE TRIGGER never_changes BEFORE UPDATE OR DELETE OR TRUNCATE ON saligan.checkpoint
    FOR EACH STATEMENT EXECUTE FUNCTION saligan.refuse();
CREATE TRIGGER never_changes BEFORE UPDATE OR DELETE OR TRUNCATE ON saligan.checkpoint_signature
    FOR EACH STATEMENT EXECUTE FUNCTION saligan.refuse();
CREATE TRIGGER never_changes BEFORE UPDATE OR DELETE OR TRUNCATE ON saligan.round_line
    FOR EACH STATEMENT EXECUTE FUNCTION saligan.refuse();
CREATE TRIGGER never_changes BEFORE UPDATE OR DELETE OR TRUNCATE ON saligan.server_mark
    FOR EACH STATEMENT EXECUTE FUNCTION saligan.refuse();
CREATE TRIGGER never_edited BEFORE UPDATE OR TRUNCATE ON saligan.entry_window
    FOR EACH STATEMENT EXECUTE FUNCTION saligan.refuse();
CREATE TRIGGER never_edited BEFORE UPDATE OR TRUNCATE ON saligan.event
    FOR EACH STATEMENT EXECUTE FUNCTION saligan.refuse();
CREATE TRIGGER never_deleted BEFORE DELETE OR TRUNCATE ON saligan.ledger
    FOR EACH STATEMENT EXECUTE FUNCTION saligan.refuse();

-- Saligan's own lasting events stay.
CREATE TRIGGER lasting_events BEFORE DELETE ON saligan.event
    FOR EACH ROW WHEN (OLD.format >= 32768 AND OLD.format NOT IN (32775, 32776))
    EXECUTE FUNCTION saligan.refuse();

-- A window goes only after its event, and never for an entry without a key.
CREATE FUNCTION saligan.check_window_delete() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.idempotency_key IS NULL OR EXISTS (
        SELECT 1 FROM saligan.event e
        WHERE e.ledger_id = OLD.ledger_id AND e.number = OLD.number
    ) THEN
        RAISE EXCEPTION 'delete the event of entry % first', OLD.number;
    END IF;
    RETURN OLD;
END
$$;
CREATE TRIGGER event_first BEFORE DELETE ON saligan.entry_window
    FOR EACH ROW EXECUTE FUNCTION saligan.check_window_delete();

-- A ledger only grows, and closes once.
CREATE FUNCTION saligan.check_ledger_update() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF (NEW.id, NEW.name, NEW.family, NEW.history, NEW.kind)
           IS DISTINCT FROM (OLD.id, OLD.name, OLD.family, OLD.history, OLD.kind)
       OR NEW.last_number < OLD.last_number
       OR (OLD.closed AND (NOT NEW.closed OR NEW.last_number <> OLD.last_number)) THEN
        RAISE EXCEPTION 'ledger % only grows', OLD.id;
    END IF;
    RETURN NEW;
END
$$;
CREATE TRIGGER only_grows BEFORE UPDATE ON saligan.ledger
    FOR EACH ROW EXECUTE FUNCTION saligan.check_ledger_update();
```

The host application's account gets only what it needs, and doesn't own the tables:

| Table | The host application's account may |
| --- | --- |
| `ledger` | Read, add, and update `last_number` and `closed` |
| `entry`, `checkpoint`, `checkpoint_signature`, `round_line`, `server_mark` | Read and add |
| `entry_window`, `event`, `owner_tag` | Read, add and delete |

## SQLite and SQLCipher

The tables are the same, with these differences:

- Names start with `saligan_`, because there are no schemas.
- Tables are `STRICT`, `bytea` becomes `BLOB`, whole numbers become `INTEGER`, and lengths are checked with `length()`.
- SQLite has no accounts. Whoever can open the file for writing can remove the rules. With SQLCipher, that takes the key. So here the witnesses' copies matter even more.

Two tables as examples. The others follow the same pattern.

```sql
CREATE TABLE saligan_entry (
    ledger_id   INTEGER NOT NULL REFERENCES saligan_ledger (id),
    number      INTEGER NOT NULL CHECK (number > 0),
    fingerprint BLOB    NOT NULL CHECK (length(fingerprint) = 32),
    PRIMARY KEY (ledger_id, number)
) STRICT;

CREATE TRIGGER saligan_entry_no_update BEFORE UPDATE ON saligan_entry
BEGIN SELECT RAISE(ABORT, 'what is recorded never changes'); END;
CREATE TRIGGER saligan_entry_no_delete BEFORE DELETE ON saligan_entry
BEGIN SELECT RAISE(ABORT, 'what is recorded never changes'); END;

CREATE TABLE saligan_event (
    ledger_id  INTEGER NOT NULL,
    number     INTEGER NOT NULL,
    format     INTEGER NOT NULL CHECK (format BETWEEN 1 AND 65535),
    saved_at   INTEGER NOT NULL CHECK (saved_at > 0),   -- seconds since 1970
    signatures BLOB    NOT NULL DEFAULT x'',
    body       BLOB    NOT NULL,
    secret     BLOB    NOT NULL CHECK (length(secret) = 32),
    PRIMARY KEY (ledger_id, number),
    FOREIGN KEY (ledger_id, number) REFERENCES saligan_entry (ledger_id, number)
) STRICT;

CREATE TRIGGER saligan_event_no_update BEFORE UPDATE ON saligan_event
BEGIN SELECT RAISE(ABORT, 'what is recorded never changes'); END;
CREATE TRIGGER saligan_event_lasting BEFORE DELETE ON saligan_event
WHEN OLD.format >= 32768 AND OLD.format NOT IN (32775, 32776)
BEGIN SELECT RAISE(ABORT, 'this event is never deleted'); END;
```

Every connection must set these, because SQLite doesn't store them all in the file:

| Setting | Why |
| --- | --- |
| `PRAGMA foreign_keys = ON` | Otherwise the references aren't checked |
| `PRAGMA recursive_triggers = ON` | Without it, `REPLACE` [deletes rows without running the delete rules](https://www.sqlite.org/lang_conflict.html) |
| `PRAGMA synchronous = EXTRA` | A saved change must survive a power cut. With a rollback journal, `FULL` [may lose the last change](https://www.sqlite.org/pragma.html#pragma_synchronous). In `WAL` mode the two are the same |
| `PRAGMA secure_delete = ON` | [Overwrites deleted contents with zeros](https://www.sqlite.org/pragma.html#pragma_secure_delete) |

## Deleting contents

In one transaction: lock the ledger that the family has in use, check the event against its entry, add [the entry that records the deletion](01-entries.md#a-deletion-byte-by-byte), and delete the row in `event`. The event may be in an earlier ledger of the family, which is closed and takes no new entries.

**Deleting a row doesn't erase every copy.** In PostgreSQL, old row versions stay until a vacuum, and the write-ahead log, replicas and backups keep copies for longer. In SQLite, copies can stay in the write-ahead log and in backups. The secret is copied along with the event, so a backup that holds both can still open the seal. The documentation must tell operators how long their own copies live.
