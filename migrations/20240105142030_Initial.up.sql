CREATE TABLE IF NOT EXISTS RoomCode
(
    id              uuid PRIMARY KEY     DEFAULT gen_random_uuid(),
    ---------------------------------------------
    room_code       smallint UNIQUE NOT NULL,
    ip_address      text NOT NULL
);
