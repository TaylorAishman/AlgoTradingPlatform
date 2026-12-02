-- 0006: append-only order events (architecture D-49; R-598).
-- Order events are the order audit trail: rows are only ever inserted.
-- Existing rows are kept as they are.

CREATE TRIGGER order_events_no_update BEFORE UPDATE ON order_events
BEGIN
    SELECT RAISE(ABORT, 'order_events is append-only');
END;

CREATE TRIGGER order_events_no_delete BEFORE DELETE ON order_events
BEGIN
    SELECT RAISE(ABORT, 'order_events is append-only');
END;
