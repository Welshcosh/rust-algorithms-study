// 모듈 선언: 각 정렬 알고리즘을 별도 파일로 분리
mod bubble_sort;
mod quick_sort;
mod merge_sort;

// 모듈에서 함수 가져오기
use bubble_sort::{bubble_sort, bubble_sort_optimized};
use quick_sort::{quick_sort, quick_sort_middle_pivot};
use merge_sort::{merge_sort, merge_sort_in_place};

use std::time::Instant;

fn main() {
    println!("=================================================================");
    println!("🦀 Rust 정렬 알고리즘 학습 프로젝트");
    println!("=================================================================");
    println!();

    // 테스트용 샘플 데이터
    let sample_data = vec![64, 34, 25, 12, 22, 11, 90, 88, 45, 50, 30, 17];

    println!("📊 원본 배열: {:?}", sample_data);
    println!();

    // 1. 버블 소트 테스트
    println!("1️⃣  버블 소트 (Bubble Sort)");
    println!("-----------------------------------------------------------------");
    let mut arr1 = sample_data.clone();
    let start = Instant::now();
    bubble_sort(&mut arr1);
    let duration = start.elapsed();
    println!("   정렬 결과: {:?}", arr1);
    println!("   실행 시간: {:?}", duration);
    println!();

    // 2. 최적화된 버블 소트 테스트
    println!("2️⃣  최적화된 버블 소트 (Optimized Bubble Sort)");
    println!("-----------------------------------------------------------------");
    let mut arr2 = sample_data.clone();
    let start = Instant::now();
    bubble_sort_optimized(&mut arr2);
    let duration = start.elapsed();
    println!("   정렬 결과: {:?}", arr2);
    println!("   실행 시간: {:?}", duration);
    println!();

    // 3. 퀵 소트 테스트
    println!("3️⃣  퀵 소트 (Quick Sort)");
    println!("-----------------------------------------------------------------");
    let mut arr3 = sample_data.clone();
    let start = Instant::now();
    quick_sort(&mut arr3);
    let duration = start.elapsed();
    println!("   정렬 결과: {:?}", arr3);
    println!("   실행 시간: {:?}", duration);
    println!();

    // 4. 퀵 소트 (중간값 피벗) 테스트
    println!("4️⃣  퀵 소트 - 중간값 피벗 (Quick Sort with Middle Pivot)");
    println!("-----------------------------------------------------------------");
    let mut arr4 = sample_data.clone();
    let start = Instant::now();
    quick_sort_middle_pivot(&mut arr4);
    let duration = start.elapsed();
    println!("   정렬 결과: {:?}", arr4);
    println!("   실행 시간: {:?}", duration);
    println!();

    // 5. 머지 소트 테스트
    println!("5️⃣  머지 소트 (Merge Sort)");
    println!("-----------------------------------------------------------------");
    let start = Instant::now();
    let arr5 = merge_sort(&sample_data);
    let duration = start.elapsed();
    println!("   정렬 결과: {:?}", arr5);
    println!("   실행 시간: {:?}", duration);
    println!();

    // 6. In-place 머지 소트 테스트
    println!("6️⃣  In-place 머지 소트 (In-place Merge Sort)");
    println!("-----------------------------------------------------------------");
    let mut arr6 = sample_data.clone();
    let start = Instant::now();
    merge_sort_in_place(&mut arr6);
    let duration = start.elapsed();
    println!("   정렬 결과: {:?}", arr6);
    println!("   실행 시간: {:?}", duration);
    println!();

    // 성능 비교 (큰 데이터셋)
    println!("=================================================================");
    println!("⚡ 성능 비교 (10,000개 요소)");
    println!("=================================================================");

    let large_data: Vec<i32> = (0..10000).rev().collect();

    // 버블 소트
    let mut arr = large_data.clone();
    let start = Instant::now();
    bubble_sort(&mut arr);
    println!("버블 소트:           {:?}", start.elapsed());

    // 최적화된 버블 소트
    let mut arr = large_data.clone();
    let start = Instant::now();
    bubble_sort_optimized(&mut arr);
    println!("최적화 버블 소트:    {:?}", start.elapsed());

    // 퀵 소트
    let mut arr = large_data.clone();
    let start = Instant::now();
    quick_sort(&mut arr);
    println!("퀵 소트:             {:?}", start.elapsed());

    // 머지 소트
    let start = Instant::now();
    let _ = merge_sort(&large_data);
    println!("머지 소트:           {:?}", start.elapsed());

    println!();
    println!("=================================================================");
    println!("✅ 테스트 완료!");
    println!("=================================================================");
}
