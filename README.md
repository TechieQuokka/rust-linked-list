# Linked List - Rust 단방향 연결 리스트 구현

Rust로 구현한 범용 단방향 연결 리스트(Singly Linked List) 라이브러리입니다. 다양한 검색 방식을 지원하며 안전한 메모리 관리를 제공합니다.

## 프로젝트 구조

```
linked_list/
├── src/
│   ├── main.rs                    # 예제 실행 코드
│   └── linked_list/
│       ├── mod.rs                 # 모듈 루트
│       ├── library/
│       │   ├── mod.rs
│       │   ├── list.rs            # 자료구조 정의 및 트레이트
│       │   └── list_impl.rs       # 트레이트 구현 및 테스트
│       └── option/
│           ├── mod.rs
│           └── compare.rs         # 검색 키 열거형 정의
├── Cargo.toml
└── README.md
```

## 주요 특징

### 1. 범용 타입 지원
- 제네릭을 활용하여 모든 타입 지원 (`Clone + PartialEq + Default` 트레이트 제약)
- `i32`, `String` 등 다양한 타입으로 리스트 생성 가능

### 2. 다양한 검색 방식
`CompareKey` 열거형을 통해 세 가지 방식의 검색을 지원합니다:

- **Index**: 인덱스 기반 검색
  ```rust
  CompareKey::Index(0)  // 첫 번째 노드
  ```

- **Value**: 값 기반 검색
  ```rust
  CompareKey::Value(&30)  // 값이 30인 노드
  ```

- **Predicate**: 조건 함수 기반 검색
  ```rust
  CompareKey::Predicate(Box::new(|value| *value == 50))  // 조건을 만족하는 노드
  ```

### 3. 안전한 메모리 관리
- Rust의 소유권 시스템을 활용한 자동 메모리 해제
- `Box<T>`를 사용하여 힙 메모리 관리
- `clear()`와 `delete()` 메서드로 명시적 메모리 정리

## 핵심 자료구조

### Node
```rust
pub struct Node<T> {
    pub data: T,
    pub next: Option<Box<Node<T>>>,
}
```
- 데이터와 다음 노드를 가리키는 포인터로 구성
- `Option`을 사용하여 리스트 끝 표현

### LinkedListType
```rust
pub struct LinkedListType<T> {
    pub(crate) head: Option<Box<Node<T>>>,
    pub(crate) size: usize,
}
```
- 더미 헤드 노드(Dummy Head) 패턴 사용
- 리스트 크기를 별도로 관리하여 O(1) 크기 조회

## API 문서

### LinkedList 트레이트

#### `new() -> Self`
빈 연결 리스트를 생성합니다.
```rust
let mut list: Box<dyn LinkedList<i32>> = Box::new(LinkedListType::new());
```

#### `insert(&mut self, data: T) -> Result<(), &'static str>`
리스트의 맨 앞에 새로운 요소를 삽입합니다.

**시간 복잡도**: O(1)

```rust
list.insert(10)?;
list.insert(20)?;
// 리스트 상태: [20] -> [10] -> None
```

#### `remove(&mut self, key: CompareKey<T>) -> Result<(), &'static str>`
지정된 조건에 맞는 첫 번째 노드를 제거합니다.

**시간 복잡도**:
- Index: O(n)
- Value: O(n)
- Predicate: O(n)

```rust
// 인덱스로 제거
list.remove(CompareKey::Index(0))?;

// 값으로 제거
list.remove(CompareKey::Value(&30))?;

// 조건 함수로 제거
list.remove(CompareKey::Predicate(Box::new(|v| *v > 50)))?;
```

#### `find(&mut self, key: CompareKey<T>) -> Result<&mut Node<T>, &'static str>`
지정된 조건에 맞는 첫 번째 노드를 찾아 가변 참조를 반환합니다.

**시간 복잡도**:
- Index: O(n)
- Value: O(n)
- Predicate: O(n)

```rust
// 노드 찾기
let node = list.find(CompareKey::Index(0))?;
println!("Data: {}", node.data);

// 노드 데이터 수정
node.data = 99;
```

#### `clear(&mut self)`
모든 데이터 노드를 제거하지만 헤드 노드는 유지합니다.
이후 `insert()` 작업이 가능합니다.

**시간 복잡도**: O(1)

```rust
list.clear();
list.insert(100)?;  // 정상 작동
```

#### `delete(&mut self)`
헤드 노드를 포함한 모든 노드를 제거합니다.
이후 `insert()` 작업이 불가능합니다.

**시간 복잡도**: O(1)

```rust
list.delete();
// 이후 insert() 호출 시 에러 발생
```

#### `size(&self) -> usize`
현재 리스트의 크기를 반환합니다.

**시간 복잡도**: O(1)

```rust
let count = list.size();
```

## 사용 예제

### 기본 사용법

```rust
use linked_list::library::list::{LinkedList, LinkedListType};
use linked_list::option::compare::CompareKey;

fn main() {
    // 리스트 생성
    let mut my_list: Box<dyn LinkedList<i32>> = Box::new(LinkedListType::new());

    // 데이터 삽입
    for number in 1..11 {
        let _ = my_list.insert(number * 10);
    }
    // 리스트 상태: [100] -> [90] -> [80] -> ... -> [10] -> None

    // 크기 확인
    println!("Size: {}", my_list.size());  // 출력: 10

    // 노드 찾기
    if let Ok(node) = my_list.find(CompareKey::Index(0)) {
        println!("First element: {}", node.data);  // 출력: 100
    }

    // 다양한 방식으로 제거
    let _ = my_list.remove(CompareKey::Value(&30));
    let _ = my_list.remove(CompareKey::Predicate(Box::new(|v| *v == 50)));
    let _ = my_list.remove(CompareKey::Index(5));

    println!("Size after removal: {}", my_list.size());  // 출력: 7

    // 리스트 정리
    my_list.clear();
    my_list.delete();
}
```

### 리스트 순회 및 출력

```rust
fn display_linked_list(current: &Node<i32>, size: usize) {
    let mut current = current;

    for _ in 0..size {
        print!("[{}] -> ", current.data);
        if let Some(ref next_node) = current.next {
            current = next_node;
        } else {
            break;
        }
    }
    println!("None");
}

// 사용 예
if let Ok(node) = my_list.find(CompareKey::Index(0)) {
    display_linked_list(node, my_list.size());
}
// 출력: [100] -> [90] -> [80] -> [70] -> [60] -> [50] -> [40] -> [30] -> [20] -> [10] -> None
```

### String 타입 사용

```rust
let mut list: LinkedListType<String> = LinkedList::new();
list.insert("Hello".to_string()).unwrap();
list.insert("World".to_string()).unwrap();

let hello = "Hello".to_string();
if let Ok(node) = list.find(CompareKey::Value(&hello)) {
    println!("{}", node.data);  // 출력: Hello
}
```

### 노드 데이터 수정

```rust
// 인덱스 1의 노드를 찾아서 값 변경
if let Ok(node) = list.find(CompareKey::Index(1)) {
    node.data = 999;
}
```

## 빌드 및 실행

### 빌드
```bash
cargo build
```

### 실행
```bash
cargo run
```

### 테스트
```bash
cargo test
```

단위 테스트는 [list_impl.rs](src/linked_list/library/list_impl.rs)에 포함되어 있으며, 다음을 검증합니다:
- 삽입 및 삭제 작업
- 다양한 검색 방식
- 경계 조건 처리
- 에러 케이스
- 메모리 정리 작업

## 설계 특징

### 1. 더미 헤드 노드(Dummy Head) 패턴
- 빈 리스트와 비어있지 않은 리스트를 동일하게 처리
- 엣지 케이스 처리 단순화
- 헤드 노드는 실제 데이터를 저장하지 않음

### 2. 내부 헬퍼 메서드
구현 세부사항은 private 메서드로 캡슐화:
- `get_previous_node_by_index()`: 인덱스로 이전 노드 찾기
- `get_previous_node_by_value()`: 값으로 이전 노드 찾기
- `get_previous_node_by_predicate()`: 조건 함수로 이전 노드 찾기

### 3. 트레이트 기반 설계
- `LinkedList` 트레이트로 인터페이스 정의
- `LinkedListType`에서 구체적 구현
- 다형성과 확장성 제공

## 제약 사항

1. **타입 제약**: 리스트에 저장되는 타입은 다음 트레이트를 구현해야 합니다:
   - `Clone`: 복사 가능
   - `PartialEq`: 비교 가능
   - `Default`: 기본값 생성 가능

2. **단방향**: 이전 노드로의 순회 불가능

3. **순차 접근**: 인덱스 접근도 O(n) 시간 복잡도

## 성능 특성

| 작업 | 시간 복잡도 | 공간 복잡도 |
|------|------------|------------|
| insert (맨 앞) | O(1) | O(1) |
| remove | O(n) | O(1) |
| find | O(n) | O(1) |
| size | O(1) | O(1) |
| clear | O(1) | O(1) |
| delete | O(1) | O(1) |

## 라이선스

이 프로젝트는 학습 목적으로 작성되었습니다.

## 버전

- **Edition**: Rust 2024
- **Version**: 0.1.0
