use std::ops::Range;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::mpsc;

struct SensorData {
    values: Vec<i32>,
}

#[derive(Debug, Clone, Copy)]
struct AnalysisResult {
    count: usize,
    sum: i64,
    min: Option<i32>,
    max: Option<i32>,
}

// --------- helper functions ---------
fn min(x: Option<i32>, y: Option<i32>) -> Option<i32> {
    match (x, y) {
        (Some(val_x), Some(val_y)) => Some(std::cmp::min(val_x, val_y)),
        _ => x.or(y),
    }
}

fn max(x: Option<i32>, y: Option<i32>) -> Option<i32> {
    match (x, y) {
        (Some(val_x), Some(val_y)) => Some(std::cmp::max(val_x, val_y)),
        _ => x.or(y),
    }
}

impl AnalysisResult {
    const fn new(count: usize, sum: i64, min: Option<i32>, max: Option<i32>) -> Self {
        Self {
            count,
            sum,
            min,
            max,
        }
    }

    // same as an empty analysis
    const fn default() -> Self {
        Self {
            count: 0,
            sum: 0,
            min: None,
            max: None,
        }
    }

    fn combine(results: &[AnalysisResult]) -> AnalysisResult {
        let mut combined = AnalysisResult::default();

        for res in results {
            combined.count += res.count;
            combined.sum += res.sum;
            combined.min = min(combined.min, res.min);
            combined.max = max(combined.max, res.max);
        }

        combined
    }
}

// iterator to the even slices of a array
fn slices(data: &[i32], slices: usize) -> impl Iterator<Item = Range<usize>> {
    if slices == 0 {
        panic!("Invalid thread count.");
    }

    let per_slice = data.len() / slices;
    let leftover = data.len() % slices;

    let mut start: usize = 0;
    let mut count: usize = 0;

    std::iter::from_fn(move || {
        if count >= slices {
            return None;
        }

        let size = per_slice + (count < leftover) as usize;
        let slice = start..(size + start);

        start += size;
        count += 1;

        Some(slice)
    })
}

// ---------------------- -----

fn analyze(data: &[i32]) -> AnalysisResult {
    if data.is_empty() {
        return AnalysisResult::default();
    }

    let mut sum: i64 = 0;
    let mut min = i32::MAX;
    let mut max = i32::MIN;

    for &val in data.iter() {
        sum += val as i64;
        min = min.min(val);
        max = max.max(val);
    }

    AnalysisResult {
        count: data.len(),
        sum: sum,
        min: Some(min),
        max: Some(max),
    }
}

fn parallel_analyze_scope_handles(data: &[i32], thread_count: usize) -> AnalysisResult {
    let results = std::thread::scope(|s| {
        let mut handles = Vec::with_capacity(thread_count);

        for range in slices(data, thread_count) {
            let handle = s.spawn(move || analyze(&data[range]));
            handles.push(handle);
        }

        handles
            .into_iter()
            .map(|h| h.join().unwrap())
            .collect::<Vec<_>>()
    });

    AnalysisResult::combine(&results)
}

fn parallel_analyze_scope_channel(data: &[i32], thread_count: usize) -> AnalysisResult {
    let (sender, receiver) = mpsc::channel();

    std::thread::scope(|s| {
        for range in slices(data, thread_count) {
            let sender = sender.clone();

            s.spawn(move || {
                let result = analyze(&data[range]);
                sender.send(result).unwrap();
            });
        }
    });

    drop(sender);

    let results = receiver.into_iter().collect::<Vec<_>>();
    AnalysisResult::combine(&results)
}

fn parallel_analyze_handles_arc(data: &[i32], thread_count: usize) -> AnalysisResult {
    let data = Arc::new(data.to_vec());

    let mut handles = Vec::with_capacity(thread_count);

    for range in slices(&data, thread_count) {
        let data = Arc::clone(&data);
        let handle = std::thread::spawn(move || analyze(&data[range]));
        handles.push(handle);
    }

    let results = handles
        .into_iter()
        .map(|h| h.join().unwrap())
        .collect::<Vec<_>>();

    AnalysisResult::combine(&results)
}

// променил съм го да връща и counter-а, за тестване
fn parallel_analyze_scope_channel_mutex(
    data: &[i32],
    thread_count: usize,
) -> (AnalysisResult, usize) {
    let counter = Arc::new(Mutex::new(0_usize));
    let (sender, receiver) = mpsc::channel();

    std::thread::scope(|s| {
        for range in slices(data, thread_count) {
            let sender = sender.clone();
            let counter = counter.clone();

            s.spawn(move || {
                let result = analyze(&data[range]);
                let mut count = counter.lock().unwrap();
                *count += result.count;

                sender.send(result).unwrap();
            });
        }
    });

    drop(sender);

    let results = receiver.into_iter().collect::<Vec<_>>();

    let counter = *counter.lock().unwrap();
    println!("Processed measurements: {counter}");
    (AnalysisResult::combine(&results), counter)
}

fn main() {
    let data = vec![12, 5, 8, 20, 3, 15, 7, 11];

    let thread_count = 3;

    let r = parallel_analyze_scope_channel_mutex(&data, thread_count);

    println!("{r:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEFAULT_ANALYSIS: AnalysisResult = AnalysisResult::default();
    const DEFAULT_THREAD_COUNT: usize = 4;

    // helper to assert equal analysis
    fn assert_analysis_eq(check: &AnalysisResult, expected: &AnalysisResult) {
        assert_eq!(
            check.count, expected.count,
            "Count should be equal to {}",
            expected.count
        );
        assert_eq!(
            check.sum, expected.sum,
            "Sum should be equal to {}",
            expected.sum
        );
        assert_eq!(
            check.min, expected.min,
            "Min should be equal to {:?}",
            expected.min
        );
        assert_eq!(
            check.max, expected.max,
            "Max should be equal to {:?}",
            expected.max
        );
    }

    // asserts that all analysis do the same thing
    fn assert_analysis_outputs(data: &SensorData, expected: &AnalysisResult, thread_count: usize) {
        assert_analysis_eq(&analyze(&data.values), expected);
        assert_analysis_eq(
            &parallel_analyze_scope_handles(&data.values, thread_count),
            expected,
        );
        assert_analysis_eq(
            &parallel_analyze_scope_channel(&data.values, thread_count),
            expected,
        );
        assert_analysis_eq(
            &parallel_analyze_handles_arc(&data.values, thread_count),
            expected,
        );
        assert_analysis_eq(
            &parallel_analyze_scope_channel_mutex(&data.values, thread_count).0,
            expected,
        );
    }

    #[test]
    fn test_empty() {
        let data = SensorData {
            values: Vec::default(),
        };

        assert_analysis_outputs(&data, &DEFAULT_ANALYSIS, DEFAULT_THREAD_COUNT);
    }

    #[test]
    fn test_single_element() {
        const ELEMENT: i32 = 5;
        let data = SensorData {
            values: vec![ELEMENT],
        };
        const EXPECTED: AnalysisResult =
            AnalysisResult::new(1, ELEMENT as i64, Some(ELEMENT), Some(ELEMENT));

        assert_analysis_outputs(&data, &EXPECTED, DEFAULT_THREAD_COUNT);
    }

    #[test]
    fn test_only_pos() {
        let data = SensorData {
            values: vec![1, 2, 3, 4],
        };
        const EXPECTED: AnalysisResult = AnalysisResult::new(4, 10, Some(1), Some(4));

        assert_analysis_outputs(&data, &EXPECTED, DEFAULT_THREAD_COUNT);
    }

    #[test]
    fn test_only_neg() {
        let data = SensorData {
            values: vec![-1, -2, -3, -4],
        };
        const EXPECTED: AnalysisResult = AnalysisResult::new(4, -10, Some(-4), Some(-1));

        assert_analysis_outputs(&data, &EXPECTED, DEFAULT_THREAD_COUNT);
    }

    #[test]
    fn test_mixed_values() {
        let data = SensorData {
            values: vec![-2, 1, 0, -1, 2],
        };
        const EXPECTED: AnalysisResult = AnalysisResult::new(5, 0, Some(-2), Some(2));

        assert_analysis_outputs(&data, &EXPECTED, DEFAULT_THREAD_COUNT);
    }

    #[test]
    fn test_duplicate_values() {
        let data = SensorData {
            values: vec![1, 1, 1, 3, 3, 3],
        };
        const EXPECTED: AnalysisResult = AnalysisResult::new(6, 12, Some(1), Some(3));

        assert_analysis_outputs(&data, &EXPECTED, DEFAULT_THREAD_COUNT);
    }

    #[test]
    #[should_panic]
    fn test_no_threads() {
        let data = SensorData {
            values: vec![1, 2, 3],
        };
        const EXPECTED: AnalysisResult = AnalysisResult::new(3, 6, Some(1), Some(3));

        assert_analysis_outputs(&data, &EXPECTED, 0);
    }

    #[test]
    fn test_single_thread() {
        let data = SensorData {
            values: vec![1, 2, 3],
        };
        const EXPECTED: AnalysisResult = AnalysisResult::new(3, 6, Some(1), Some(3));

        assert_analysis_outputs(&data, &EXPECTED, 1);
    }

    #[test]
    fn test_too_many_threads() {
        let data = SensorData {
            values: vec![1, 2, 3],
        };
        const EXPECTED: AnalysisResult = AnalysisResult::new(3, 6, Some(1), Some(3));

        assert_analysis_outputs(&data, &EXPECTED, data.values.len() + 1);
    }

    #[test]
    fn test_counter() {
        let data = SensorData {
            values: vec![1, 2, 3],
        };
        const EXPECTED: AnalysisResult = AnalysisResult::new(3, 6, Some(1), Some(3));

        let (_, count) = parallel_analyze_scope_channel_mutex(&data.values, DEFAULT_THREAD_COUNT);

        assert_eq!(
            count, EXPECTED.count,
            "Mutex count should be {}",
            EXPECTED.count
        );
    }
}
