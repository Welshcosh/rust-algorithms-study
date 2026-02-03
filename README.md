# 📚 Rust 정렬 알고리즘 

---

### 1: 기초 개념 이해

**버블 소트**
- [ ] `src/bubble_sort.rs` 코드 리뷰
- [ ] 소유권, 가변 참조 개념 정리
- [ ] 테스트 코드 실행 및 분석

**퀵 소트**
- [ ] `src/quick_sort.rs` 코드 리뷰
- [ ] 재귀, 슬라이싱 개념 정리
- [ ] 파티션 알고리즘 시각화

**머지 소트**
- [ ] `src/merge_sort.rs` 코드 리뷰
- [ ] Vec, Clone, 소유권 이동 개념 정리
- [ ] 병합 과정 시각화

**정리**
- [ ] 세 알고리즘 비교표 작성
- [ ] 성능 차이 분석

---

## 🎯

### 1: 버블 소트로 Rust 기초

#### 목표
- 가변 참조 (&mut) 이해
- 제네릭과 트레이트 바운드 이해
- 반복문과 조건문 활용

#### 실습

**1: 코드 읽고 주석 추가하기**

```rust
pub fn bubble_sort<T: Ord>(arr: &mut [T]) {
    let len = arr.len();

    for i in 0..len {
        for j in 0..len - 1 - i {
            // Q: 왜 len - 1 - i인가?
            // A: 매 반복마다 가장 큰 원소가 뒤로 정렬되기 때문. 이미 정렬된 뒷부분을 제외하고 사용함.

            if arr[j] > arr[j + 1] {
                // Q: swap은 어떻게 동작하는가?
                // A: arr.swap(j, j + 1)은 배열의 j번째와 (j+1)번째 원소의 위치를 교환함.
                arr.swap(j, j + 1);
            }
        }
    }
}
```

**2: 다른 데이터 타입 테스트**

```rust
#[test]
fn my_test_floats() {
    let mut arr = vec![3.14, 2.71, 1.41, 1.73];
    bubble_sort(&mut arr);
    // 예상 결과: [1.41, 1.73, 2.71, 3.14]
}

#[test]
fn my_test_strings() {
    let mut arr = vec!["rust", "solana", "blockchain"];
    bubble_sort(&mut arr);
    // 예상 결과: [blockchain, rust, solana]
}
```

**3: 커스텀 구조체 정렬**

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
struct Student {
    name: String,
    score: u32,
}

// Ord와 PartialOrd 트레이트 구현
impl Ord for Student {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // 점수를 기준으로 비교
        self.score.cmp(&other.score)
    }
}

impl PartialOrd for Student {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
```

---

### 2: 퀵 소트로 재귀 마스터하기

#### 학습 목표
- 재귀 함수 이해
- 슬라이싱 문법 완벽 이해
- 분할 정복 패러다임 이해

#### 실습

**1: 재귀 호출 트리 그리기**

배열 `[5, 2, 8, 1, 9]`에 대해 퀵 소트의 재귀 호출 트리 그리기

```
[5, 2, 8, 1, 9]
       ↓ partition (pivot=9)
[5, 2, 8, 1] | 9 | []
       ↓ partition (pivot=1)
[] | 1 | [5, 2, 8]
            ↓ partition (pivot=8)
        [5, 2] | 8 | []
          ↓partition (pivot=2)
      [] | 2 | [5]

최종 결과: [1, 2, 5, 8, 9]
```

**2: 파티션 과정 시뮬레이션**

```rust
// 배열: [64, 34, 25, 12, 22, 11, 90]
// 피벗: 90 (마지막 요소)

// 단계별 배열 상태:
// 초기: [64, 34, 25, 12, 22, 11, 90], i=-1
// i=0, j=0: arr[0]=64 <= 90? Yes → swap(0,0) → [64, 34, 25, 12, 22, 11, 90], i=1
// i=1, j=1: arr[1]=34 <= 90? Yes → swap(1,1) → [64, 34, 25, 12, 22, 11, 90], i=2
// ...
// 최종: [64, 34, 25, 12, 22, 11, 90]
// 피벗 위치 : 인덱스 6 (그대로)
```

**3: 피벗 선택 전략 비교**

```rust
// 이미 정렬된 배열에서 각 버전의 성능 비교
let sorted = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

// 마지막 요소 피벗 버전
let mut arr1 = sorted.clone();
quick_sort(&mut arr1);
// Q: 최악의 시간 복잡도는? O(n^2)
// 이유 : 이미 정렬된 배열에서 마지막 요소를 피벗으로 선택하면
//       매번 한쪽만 커지는 불균형한 분할 발생
//       [1, 2, 3, 4, 5, 6, 7, 8, 9] | 10 | []
//       [1, 2, 3, 4, 5, 6, 7, 8] | 9 | []
//       ... (n번의 분할, 각 단계마다 n 비교)

// 중간 요소 피벗 버전
let mut arr2 = sorted.clone();
quick_sort_middle_pivot(&mut arr2);
// Q: 시간 복잡도는? O(n log n)
// 이유 : 중간 요소를 피벗으로 선택하면 정렬된 배열도
//       균형잡힌 분할 가능
//       [1, 2, 3, 4] | 5 | [6, 7, 8, 9, 10]
//       log n 깊이의 재귀 트리 형성
```

---

### 3: 머지 소트로 소유권

#### 목표
- Vec<T>와 슬라이스의 차이
- Clone 트레이트 
- 소유권 이동 vs 참조


**Q1: 메모리 흐름 분석**

```rust
pub fn merge_sort<T: Ord + Clone>(arr: &[T]) -> Vec<T> {
    // Q1: 왜 &[T]를 받고 Vec<T>를 반환하나?
    // A: 
    // - &[T] (슬라이스 참조)를 받는 이유 :
    //   원본 배열을 빌려서 읽기만 하고 소유권을 가져가지 않음
    //   불필요한 복사를 방지하고 효율적
    // - Vec[T]를 반환하는 이유 :
    //   정렬된 새로운 배열을 생성해서 소유권을 넘겨줌
    //   호출자가 결과를 자유롭게 사용 가능

    let left = merge_sort(&arr[0..mid]);
    // Q2: left의 타입은? 소유권은 누구에게?
    // A: 
    // - 타입: Vec<T>
    // - 소유권: left 변수가 소유
    //   재귀 호출에서 반환된 새로운 Vec의 소유권을 받음

    merge(&left, &right)
    // Q3: merge의 반환값 소유권은?
    // A: 
    // - merge_sort 함수의 호출자에게 이동됨
    // - merge가 생성한 새로운 Vec<T>의 소유권이 반환됨
}
```

**Q2: Clone vs Copy**

```rust
// Clone이 필요한 경우
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct BigData {
    values: Vec<i32>,  // 힙 메모리 사용
}

// Copy가 가능한 경우
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Point {
    x: i32,  // 스택 메모리만 사용
    y: i32,
}

// Q: BigData에는 왜 Copy를 사용할 수 없나?
// A: 
// Copy 트레이트는 스택에만 저장되는 단순 타입에만 사용 가능.
// 
// BigData는 Vec<i32>를 포함하는데:
// - Vec은 힙 메모리를 가리키는 포인터를 포함
// - 단순 비트 복사(Copy)하면 같은 힙 메모리를 가리키는 
//   두 개의 포인터가 생김 (double free 위험!)
// - 따라서 Vec은 Copy를 구현하지 않고 Clone만 구현
// 
// Point는 i32 두 개만 가지므로:
// - 모든 데이터가 스택에 저장
// - 비트 단위 복사가 안전
// - Copy 트레이트 사용 가능
//
// 규칙: Copy를 구현하려면 모든 필드가 Copy여야 함
```

**Q3: 안정 정렬 중요성 이해**

```rust
// 학생 성적 정렬
let mut students = vec![
    Student { name: "Alice", score: 85 },
    Student { name: "Bob", score: 85 },
    Student { name: "Charlie", score: 90 },
];

// 점수로 정렬 (안정 정렬)
merge_sort(&mut students);

// Q: Alice와 Bob의 순서가 유지되는가?
// A: 
// 유지 됨.
// 머지 소트는 안정 정렬이므로 같은 값(score: 85)을 가진
// Alice와 Bob의 원래 순서가 그대로 유지됨.
// 
// 결과: [Alice(85), Bob(85), Charlie(90)]

// Q: 왜 안정 정렬이 중요한가?
// A:
// 1. 다중 기준 정렬 가능:
//    - 먼저 이름으로 정렬 → 그 다음 점수로 정렬
//    - 같은 점수 내에서 이름순이 유지됨
//
// 2. 데이터베이스/UI 정렬:
//    - 사용자가 여러 컬럼을 차례로 정렬할 때
//    - 이전 정렬 순서가 보존되어 예측 가능한 결과
//
// 3. 원본 순서의 의미가 있을 때:
//    - 입력 순서(등록 순서, 시간 순서 등)가 중요한 경우
//    - 같은 값이라도 먼저 온 것을 우선시
//
// 예시:
// 학생들을 먼저 이름순 정렬 → Alice, Bob, Charlie
// 그 다음 점수로 안정 정렬 → Alice(85), Bob(85), Charlie(90)
// 만약 불안정 정렬이었다면 → Bob(85), Alice(85), Charlie(90) 될 수도 있음
```

---

## 🧪 심화

### Q1: 힙 소트 구현

```rust
pub fn heap_sort<T: Ord>(arr: &mut [T]) {
    let len = arr.len();
    
    // 1단계: 최대 힙 구성 (heapify)
    // 마지막 부모 노드부터 역순으로 힙 속성 만족시키기
    for i in (0..len / 2).rev() {
        heapify(arr, len, i);
    }
    
    // 2단계: 하나씩 추출하여 정렬
    for i in (1..len).rev() {
        // 최대값(루트)을 배열 끝으로 이동
        arr.swap(0, i);
        // 힙 크기를 줄이고 다시 힙 속성 복구
        heapify(arr, i, 0);
    }
}

// 힙 속성을 유지하는 함수
fn heapify<T: Ord>(arr: &mut [T], heap_size: usize, root: usize) {
    let mut largest = root;
    let left = 2 * root + 1;   // 왼쪽 자식
    let right = 2 * root + 2;  // 오른쪽 자식
    
    // 왼쪽 자식이 루트보다 크면
    if left < heap_size && arr[left] > arr[largest] {
        largest = left;
    }
    
    // 오른쪽 자식이 현재 가장 큰 값보다 크면
    if right < heap_size && arr[right] > arr[largest] {
        largest = right;
    }
    
    // 루트가 가장 크지 않으면 교환하고 재귀적으로 heapify
    if largest != root {
        arr.swap(root, largest);
        heapify(arr, heap_size, largest);
    }
}
```

### Q2: 계수 정렬 구현

```rust
// O(n + k) 시간 복잡도
pub fn counting_sort(arr: &mut [u32]) {
    if arr.is_empty() {
        return;
    }
    
    // 1단계: 최대값 찾기
    let max_val = *arr.iter().max().unwrap();
    
    // 2단계: 카운트 배열 생성
    let mut count = vec![0usize; (max_val + 1) as usize];
    
    // 3단계: 각 숫자의 출현 횟수 세기
    for &num in arr.iter() {
        count[num as usize] += 1;
    }
    
    // 4단계: 누적 합 계산 (위치 정보)
    for i in 1..count.len() {
        count[i] += count[i - 1];
    }
    
    // 5단계: 결과 배열에 정렬된 값 배치
    let mut output = vec![0u32; arr.len()];
    for &num in arr.iter().rev() {
        count[num as usize] -= 1;
        output[count[num as usize]] = num;
    }
    
    // 6단계: 원본 배열에 복사
    arr.copy_from_slice(&output);
}
```

### Q3: 병렬 머지 소트

```rust
// rayon 크레이트 사용
use rayon::prelude::*;

pub fn parallel_merge_sort<T: Ord + Clone + Send>(arr: &[T]) -> Vec<T> {
    // 기저 사례: 작은 배열은 순차 정렬
    if arr.len() <= 1 {
        return arr.to_vec();
    }
    
    // 임계값: 너무 작은 작업은 병렬화 오버헤드가 더 큼
    const THRESHOLD: usize = 1000;
    
    if arr.len() < THRESHOLD {
        // 순차 머지 소트
        return sequential_merge_sort(arr);
    }
    
    let mid = arr.len() / 2;
    
    // 병렬로 좌우 분할 정렬
    let (left, right) = rayon::join(
        || parallel_merge_sort(&arr[0..mid]),
        || parallel_merge_sort(&arr[mid..])
    );
    
    merge(&left, &right)
}

// 순차 머지 소트 (작은 배열용)
fn sequential_merge_sort<T: Ord + Clone>(arr: &[T]) -> Vec<T> {
    if arr.len() <= 1 {
        return arr.to_vec();
    }
    
    let mid = arr.len() / 2;
    let left = sequential_merge_sort(&arr[0..mid]);
    let right = sequential_merge_sort(&arr[mid..]);
    
    merge(&left, &right)
}

// 병합 함수
fn merge<T: Ord + Clone>(left: &[T], right: &[T]) -> Vec<T> {
    let mut result = Vec::with_capacity(left.len() + right.len());
    let mut i = 0;
    let mut j = 0;
    
    while i < left.len() && j < right.len() {
        if left[i] <= right[j] {
            result.push(left[i].clone());
            i += 1;
        } else {
            result.push(right[j].clone());
            j += 1;
        }
    }
    
    result.extend_from_slice(&left[i..]);
    result.extend_from_slice(&right[j..]);
    
    result
}
```

---

## 📊 알고리즘 비교표 

| 특성 | 버블 소트 | 퀵 소트 | 머지 소트 |
|-----|---------|--------|----------|
| 시간 복잡도 (최선) | O(n) | O(n log n) | O(n log n) |
| 시간 복잡도 (평균) | O(n^2) | O(n log n) | O(n log n) |
| 시간 복잡도 (최악) | O(n^2) | O(n^2) | O(n log n) |
| 공간 복잡도 | O(1) | O(log n) | O(n) |
| 안정 정렬? | yes | no | yes |
| In-place? | yes | yes | no |
| 장점 | 구현이 매우 간단, 추가 메모리 불필요 | 평균적으로 매우 빠름, 캐시 효율적 | 항상 O(n log n)보장, 안정 정렬 |
| 단점 | 매우 느림, 실용성 낮음 | 최악의 경우O(n^2), 불안정 정렬 | 추가 메모리O(n)필요 |
| 사용 시나리오 | 교육용, 거의 정렬된 작은 배열 | 일반적인 정렬(Rust의 unstable_sort), 속도 우선 | 안정성이 중요한 경우(Rust의 sort), 연결 리스트 정렬 |

---

## 💡 Rust 개념 복습

### 소유권 (Ownership)

**Q1**: 다음 코드의 문제점은?
```rust
let arr1 = vec![1, 2, 3];
let arr2 = arr1;
println!("{:?}", arr1);
```

arr1의 소유권이 arr2로 이동했기 때문에 arr1은 더 이상 사용할 수 없음.


**Q2**: 어떻게 수정해야 하나?

1. Clone: `let arr2 = arr1.clone();`
2. 참조: `let arr2 = &arr1;`


### 빌림 (Borrowing)

**Q3**: 다음 코드의 문제점은?
```rust
let mut arr = vec![1, 2, 3];
let ref1 = &arr;
let ref2 = &mut arr;
println!("{:?}", ref1);
```

불변 참조와 가변 참조를 동시에 사용할 수 없음.


### 트레이트 (Traits)

**Q4**: 다음 코드에서 필요한 트레이트는?
```rust
pub fn my_sort<T: ?>(arr: &mut [T]) {
    if arr[0] > arr[1] {  // 비교
        arr.swap(0, 1);
    }
}
```

`Ord` 또는 `PartialOrd` 트레이트가 필요함.


---

