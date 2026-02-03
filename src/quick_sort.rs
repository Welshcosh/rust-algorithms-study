/// # 퀵 소트 (Quick Sort)
///
/// ## 개념
/// - 분할 정복(Divide and Conquer) 알고리즘
/// - 피벗(pivot)을 선택하고, 피벗보다 작은 값은 왼쪽, 큰 값은 오른쪽으로 분할
/// - 재귀적으로 각 부분을 정렬
///
/// ## 시간 복잡도
/// - 최선: O(n log n) - 피벗이 항상 중간값일 때
/// - 평균: O(n log n)
/// - 최악: O(n²) - 이미 정렬된 배열에서 첫/끝 요소를 피벗으로 선택할 때
///
/// ## 공간 복잡도
/// - O(log n) - 재귀 호출 스택
///
/// ## Rust 학습 포인트
/// 1. **재귀 함수**: 자기 자신을 호출하는 함수
/// 2. **슬라이싱**: 배열의 일부분을 참조하는 방법
/// 3. **가변/불변 참조**: &arr vs &mut arr
/// 4. **범위 표현**: 0..i (i 미포함), 0..=i (i 포함)

pub fn quick_sort<T: Ord>(arr: &mut [T]) {
    let len = arr.len();
    if len <= 1 {
        return;  // 기저 조건: 배열 크기가 1 이하면 이미 정렬됨
    }

    // 파티션을 수행하고 피벗의 최종 위치를 얻음
    let pivot_index = partition(arr);

    // 피벗 왼쪽 부분 재귀 정렬
    // &mut arr[0..pivot_index] - 슬라이스: 0부터 pivot_index 직전까지
    quick_sort(&mut arr[0..pivot_index]);

    // 피벗 오른쪽 부분 재귀 정렬
    // &mut arr[pivot_index + 1..] - 슬라이스: pivot_index+1부터 끝까지
    quick_sort(&mut arr[pivot_index + 1..]);
}

/// 파티션 함수: 배열을 피벗 기준으로 분할
///
/// ## 동작 방식 (Lomuto partition scheme)
/// 1. 마지막 요소를 피벗으로 선택
/// 2. 작은 요소들을 왼쪽으로 이동
/// 3. 피벗을 중간 위치로 이동
/// 4. 피벗의 최종 인덱스 반환
fn partition<T: Ord>(arr: &mut [T]) -> usize {
    let len = arr.len();
    let pivot_index = len - 1;  // 마지막 요소를 피벗으로 선택

    let mut i = 0;  // 작은 요소들의 경계

    // j는 현재 검사 중인 요소
    for j in 0..pivot_index {
        // 현재 요소가 피벗보다 작거나 같으면
        if arr[j] <= arr[pivot_index] {
            // i 위치와 교환 (작은 요소들을 왼쪽으로 모음)
            arr.swap(i, j);
            i += 1;
        }
    }

    // 피벗을 중간 위치로 이동
    arr.swap(i, pivot_index);

    i  // 피벗의 최종 위치 반환
}

/// 퀵 소트 (중간값을 피벗으로 선택하는 버전)
///
/// ## 최적화
/// - 중간 요소를 피벗으로 선택하면 이미 정렬된 배열에서도 성능 유지
pub fn quick_sort_middle_pivot<T: Ord>(arr: &mut [T]) {
    let len = arr.len();
    if len <= 1 {
        return;
    }

    // 중간 요소를 마지막으로 이동 (partition 함수 재사용)
    let middle = len / 2;
    arr.swap(middle, len - 1);

    let pivot_index = partition(arr);

    quick_sort_middle_pivot(&mut arr[0..pivot_index]);
    quick_sort_middle_pivot(&mut arr[pivot_index + 1..]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quick_sort() {
        let mut arr = vec![64, 34, 25, 12, 22, 11, 90];
        quick_sort(&mut arr);
        assert_eq!(arr, vec![11, 12, 22, 25, 34, 64, 90]);
    }

    #[test]
    fn test_quick_sort_empty() {
        let mut arr: Vec<i32> = vec![];
        quick_sort(&mut arr);
        assert_eq!(arr, vec![]);
    }

    #[test]
    fn test_quick_sort_single() {
        let mut arr = vec![42];
        quick_sort(&mut arr);
        assert_eq!(arr, vec![42]);
    }

    #[test]
    fn test_quick_sort_duplicates() {
        let mut arr = vec![5, 2, 8, 2, 9, 1, 5];
        quick_sort(&mut arr);
        assert_eq!(arr, vec![1, 2, 2, 5, 5, 8, 9]);
    }

    #[test]
    fn test_quick_sort_already_sorted() {
        let mut arr = vec![1, 2, 3, 4, 5];
        quick_sort(&mut arr);
        assert_eq!(arr, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_quick_sort_middle_pivot() {
        let mut arr = vec![1, 2, 3, 4, 5];  // 이미 정렬된 경우에도 효율적
        quick_sort_middle_pivot(&mut arr);
        assert_eq!(arr, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_quick_sort_chars() {
        let mut arr = vec!['d', 'a', 'c', 'b'];
        quick_sort(&mut arr);
        assert_eq!(arr, vec!['a', 'b', 'c', 'd']);
    }
}
