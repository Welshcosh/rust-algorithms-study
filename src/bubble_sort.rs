/// # 버블 소트 (Bubble Sort)
///
/// ## 개념
/// - 인접한 두 요소를 비교하여 정렬하는 가장 기본적인 알고리즘
/// - 큰 값이 배열의 끝으로 "거품처럼" 올라간다고 해서 버블 소트
///
/// ## 시간 복잡도
/// - 최선: O(n) - 이미 정렬된 경우 (최적화 버전)
/// - 평균: O(n²)
/// - 최악: O(n²)
///
/// ## 공간 복잡도
/// - O(1) - in-place 정렬
///
/// ## Rust 학습 포인트
/// 1. **가변 참조 (&mut)**: 배열을 직접 수정하기 위해 가변 참조 사용
/// 2. **제네릭 타입 (T)**: 모든 타입에 대해 동작하는 범용 함수
/// 3. **트레이트 바운드 (Ord)**: 비교 가능한 타입만 허용
/// 4. **슬라이스 ([T])**: 배열의 일부를 참조

pub fn bubble_sort<T: Ord>(arr: &mut [T]) {
    let len = arr.len();

    // 외부 루프: n-1번 반복
    for i in 0..len {
        // 내부 루프: 정렬되지 않은 부분만 반복
        for j in 0..len - 1 - i {
            // 인접한 두 요소 비교
            if arr[j] > arr[j + 1] {
                // Rust의 swap 메서드: 소유권 걱정 없이 두 요소 교환
                arr.swap(j, j + 1);
            }
        }
    }
}

/// 최적화된 버블 소트 (Early termination)
///
/// ## 최적화 포인트
/// - 한 번의 순회에서 교환이 일어나지 않으면 이미 정렬됨
/// - swapped 플래그로 조기 종료 가능
pub fn bubble_sort_optimized<T: Ord>(arr: &mut [T]) {
    let len = arr.len();

    for i in 0..len {
        let mut swapped = false;

        for j in 0..len - 1 - i {
            if arr[j] > arr[j + 1] {
                arr.swap(j, j + 1);
                swapped = true;  // 교환이 발생했음을 표시
            }
        }

        // 교환이 없었다면 이미 정렬됨
        if !swapped {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bubble_sort() {
        let mut arr = vec![64, 34, 25, 12, 22, 11, 90];
        bubble_sort(&mut arr);
        assert_eq!(arr, vec![11, 12, 22, 25, 34, 64, 90]);
    }

    #[test]
    fn test_bubble_sort_empty() {
        let mut arr: Vec<i32> = vec![];
        bubble_sort(&mut arr);
        assert_eq!(arr, vec![]);
    }

    #[test]
    fn test_bubble_sort_single() {
        let mut arr = vec![42];
        bubble_sort(&mut arr);
        assert_eq!(arr, vec![42]);
    }

    #[test]
    fn test_bubble_sort_strings() {
        let mut arr = vec!["rust", "go", "python", "c++"];
        bubble_sort(&mut arr);
        assert_eq!(arr, vec!["c++", "go", "python", "rust"]);
    }

    #[test]
    fn test_bubble_sort_optimized() {
        let mut arr = vec![1, 2, 3, 4, 5];  // 이미 정렬됨
        bubble_sort_optimized(&mut arr);
        assert_eq!(arr, vec![1, 2, 3, 4, 5]);
    }
}
