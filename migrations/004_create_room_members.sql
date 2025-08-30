-- 채팅방 멤버 테이블 생성
CREATE TABLE room_members (
    room_id UUID REFERENCES rooms(id) ON DELETE CASCADE,
    user_id UUID REFERENCES users(id) ON DELETE CASCADE,
    role VARCHAR(20) DEFAULT 'member' CHECK (role IN ('owner', 'admin', 'member')),
    joined_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    PRIMARY KEY (room_id, user_id)
);

-- 인덱스 생성
CREATE INDEX idx_room_members_user ON room_members(user_id);
CREATE INDEX idx_room_members_role ON room_members(role);
CREATE INDEX idx_room_members_joined_at ON room_members(joined_at);

-- 방장이 방을 생성할 때 자동으로 멤버로 추가하는 함수
CREATE OR REPLACE FUNCTION add_owner_to_room()
RETURNS TRIGGER AS $$
BEGIN
    INSERT INTO room_members (room_id, user_id, role)
    VALUES (NEW.id, NEW.owner_id, 'owner');
    RETURN NEW;
END;
$$ language 'plpgsql';

-- 방 생성시 방장을 자동으로 멤버로 추가하는 트리거
CREATE TRIGGER add_owner_to_room_trigger
    AFTER INSERT ON rooms
    FOR EACH ROW
    EXECUTE FUNCTION add_owner_to_room();