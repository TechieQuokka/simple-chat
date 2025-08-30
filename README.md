# Simple Chat 🚀

Rust로 만든 간단한 채팅 애플리케이션입니다.

## 기능

- ✅ 사용자 이름 설정
- ✅ 실시간 메시지 송수신
- ✅ 명령어 시스템
- ✅ 사용자 목록 확인
- ✅ 최근 메시지 조회

## 사용법

### 설치 및 실행

```bash
# 저장소 클론
git clone https://github.com/TechieQuokka/simple-chat.git
cd simple-chat

# 실행
cargo run
```

### 명령어

- `/help` - 도움말 표시
- `/users` - 현재 참여자 목록
- `/recent` - 최근 메시지 5개 표시
- `/quit` - 채팅 종료

## 요구사항

- Rust 1.70 이상
- Cargo

## 개발 환경

```bash
# 의존성 설치
cargo build

# 개발 모드 실행
cargo run

# 릴리즈 빌드
cargo build --release
```

## TODO

- [ ] 네트워크 멀티유저 지원
- [ ] 채팅 기록 저장
- [ ] 웹 인터페이스
- [ ] 방 시스템

## 라이선스

MIT License
