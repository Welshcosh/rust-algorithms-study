/// # 머지 소트 (Merge Sort)
///
/// ## 개념
/// - 분할 정복(Divide and Conquer) 알고리즘
/// - 배열을 절반으로 나누고, 각각을 정렬한 후 병합
/// - 안정 정렬(Stable Sort): 동일한 값의 순서가 유지됨
///
/// ## 시간 복잡도
/// - 최선: O(n log n)
/// - 평균: O(n log n)
/// - 최악: O(n log n) - 항상 일정한 성능
///
/// ## 공간 복잡도
/// - O(n) - 병합 시 임시 배열 필요
///
/// ## Rust 학습 포인트
/// 1. **Vec<T>**: 동적 크기 배열, 힙 메모리 할당
/// 2. **Clone 트레이트**: 값의 깊은 복사
/// 3. **소유권 이동**: 벡터를 반환하면서 소유권 이동
/// 4. **반복자(Iterator)**: to_vec(), iter() 등

pub fn merge_sort<T: Ord + Clone>(arr: &[T]) -> Vec<T> {
    let len = arr.len();

    // 기저 조건: 배열 크기가 1 이하면 이미 정렬됨
    if len <= 1 {
        return arr.to_vec();  // 슬라이스를 Vec으로 변환
    }

    // 배열을 절반으로 분할
    let mid = len / 2;

    // 왼쪽 절반을 재귀적으로 정렬
    // &arr[0..mid]: 0부터 mid 직전까지의 슬라이스
    let left = merge_sort(&arr[0..mid]);

    // 오른쪽 절반을 재귀적으로 정렬
    // &arr[mid..]: mid부터 끝까지의 슬라이스
    let right = merge_sort(&arr[mid..]);

    // 정렬된 두 부분을 병합
    merge(&left, &right)
}

/// 두 개의 정렬된 배열을 하나의 정렬된 배열로 병합
///
/// ## 동작 방식
/// 1. 두 배열의 첫 요소부터 비교
/// 2. 작은 값을 결과 배열에 추가
/// 3. 한쪽 배열이 끝나면 나머지를 모두 추가
fn merge<T: Ord + Clone>(left: &[T], right: &[T]) -> Vec<T> {
    let mut result = Vec::with_capacity(left.len() + right.len());
    let mut i = 0;  // left 배열의 인덱스
    let mut j = 0;  // right 배열의 인덱스

    // 두 배열을 비교하며 병합
    while i < left.len() && j < right.len() {
        if left[i] <= right[j] {
            // Clone 트레이트: 값의 복사본 생성
            result.push(left[i].clone());
            i += 1;
        } else {
            result.push(right[j].clone());
            j += 1;
        }
    }

    // 남은 요소들 추가 (한쪽 배열이 먼저 끝난 경우)
    while i < left.len() {
        result.push(left[i].clone());
        i += 1;
    }

    while j < right.len() {
        result.push(right[j].clone());
        j += 1;
    }

    result  // 소유권을 호출자에게 이동
}

/// In-place 머지 소트 (공간 복잡도 최적화)
///
/// ## 특징
/// - 원본 배열을 직접 수정 (메모리 효율적)
/// - 임시 배열을 사용하지만 매번 새로 할당하지 않음
pub fn merge_sort_in_place<T: Ord + Clone>(arr: &mut [T]) {
    let len = arr.len();
    if len <= 1 {
        return;
    }

    let mid = len / 2;

    // 왼쪽과 오른쪽을 각각 정렬
    merge_sort_in_place(&mut arr[0..mid]);
    merge_sort_in_place(&mut arr[mid..]);

    // 병합 결과를 임시 벡터에 저장
    let merged = merge(&arr[0..mid], &arr[mid..]);

    // 임시 벡터를 원본 배열로 복사
    arr.clone_from_slice(&merged);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merge_sort() {
        let arr = vec![64, 34, 25, 12, 22, 11, 90];
        let sorted = merge_sort(&arr);
        assert_eq!(sorted, vec![11, 12, 22, 25, 34, 64, 90]);
    }

    #[test]
    fn test_merge_sort_empty() {
        let arr: Vec<i32> = vec![];
        let sorted = merge_sort(&arr);
        assert_eq!(sorted, vec![]);
    }

    #[test]
    fn test_merge_sort_single() {
        let arr = vec![42];
        let sorted = merge_sort(&arr);
        assert_eq!(sorted, vec![42]);
    }

    #[test]
    fn test_merge_sort_duplicates() {
        let arr = vec![5, 2, 8, 2, 9, 1, 5];
        let sorted = merge_sort(&arr);
        assert_eq!(sorted, vec![1, 2, 2, 5, 5, 8, 9]);
    }

    #[test]
    fn test_merge_sort_strings() {
        let arr = vec!["rust", "go", "python", "c++", "java"];
        let sorted = merge_sort(&arr);
        assert_eq!(sorted, vec!["c++", "go", "java", "python", "rust"]);
    }

    #[test]
    fn test_merge_sort_in_place() {
        let mut arr = vec![64, 34, 25, 12, 22, 11, 90];
        merge_sort_in_place(&mut arr);
        assert_eq!(arr, vec![11, 12, 22, 25, 34, 64, 90]);
    }

    #[test]
    fn test_stability() {
        // 머지 소트는 안정 정렬임을 확인
        #[derive(Debug, Clone, PartialEq, Eq)]
        struct Item {
            key: i32,
            value: String,
        }

        impl Ord for Item {
            fn cmp(&self, other: &Self) -> std::cmp::Ordering {
                self.key.cmp(&other.key)
            }
        }

        impl PartialOrd for Item {
            fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
                Some(self.cmp(other))
            }
        }

        let arr = vec![
            Item { key: 1, value: "first".to_string() },
            Item { key: 2, value: "second".to_string() },
            Item { key: 1, value: "third".to_string() },
        ];

        let sorted = merge_sort(&arr);

        // key가 1인 항목들의 순서가 유지되어야 함
        assert_eq!(sorted[0].value, "first");
        assert_eq!(sorted[1].value, "third");
        assert_eq!(sorted[2].value, "second");
    }
}
