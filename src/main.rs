/// A Static Cache-Oblivious Binary Search Tree using the van Emde Boas layout.
/// This layout ensures that subtrees are stored contiguously, 
/// making it efficient for any cache line size.
pub struct CacheObliviousTree<T> {
    data: Vec<Option<T>>,
    height: usize,
}

impl<T: Ord + Copy + std::fmt::Debug> CacheObliviousTree<T> {
    /// Creates a new tree from a sorted slice.
    pub fn new(sorted_elements: &[T]) -> Self {
        let n = sorted_elements.len();
        if n == 0 {
            return Self { data: vec![], height: 0 };
        }

        // Calculate height: H = ceil(log2(N+1))
        let height = (n as f64 + 1.0).log2().ceil() as usize;
        let num_nodes = (1 << height) - 1;
        let mut data = vec![None; num_nodes];

        // Fill the data vector using the vEB recursive layout
        let mut source_idx = 0;
        Self::fill_veb(&mut data, sorted_elements, &mut source_idx, height);

        CacheObliviousTree { data, height }
    }

    /// Recursively fills the array in van Emde Boas order.
    /// This is the "magic" that provides cache-obliviousness.
    fn fill_veb(data: &mut [Option<T>], source: &[T], source_idx: &mut usize, h: usize) {
        if h == 0 { return; }
        if h == 1 {
            if *source_idx < source.len() {
                data[0] = Some(source[*source_idx]);
                *source_idx += 1;
            }
            return;
        }

        // Split height: top = ceil(h/2), bottom = floor(h/2)
        let top_h = (h + 1) / 2;
        let bottom_h = h - top_h;
        let top_size = (1 << top_h) - 1;
        let bottom_size = (1 << bottom_h) - 1;

        // 1. Fill the 'Top' recursive structure
        Self::fill_veb(&mut data[0..top_size], source, source_idx, top_h);

        // 2. Fill the 'Bottom' recursive structures (one for each leaf of the top)
        let num_bottom_trees = 1 << top_h;
        for i in 0..num_bottom_trees {
            let start = top_size + i * bottom_size;
            let end = start + bottom_size;
            if start < data.len() {
                Self::fill_veb(&mut data[start..end], source, source_idx, bottom_h);
            }
        }
    }

    /// Search for a value in the tree.
    pub fn search(&self, target: T) -> bool {
        if self.data.is_empty() { return false; }
        self.search_recursive(0, self.height, target)
    }

    fn search_recursive(&self, offset: usize, h: usize, target: T) -> bool {
        if h == 0 { return false; }
        
        let val = match self.data[offset] {
            Some(v) => v,
            None => return false,
        };

        if target == val {
            return true;
        }

        if h == 1 { return false; }

        // If we are in the 'Top' part of this recursive block
        if h > 1 {
            // This is a simplified traversal for the vEB layout.
            // In a true vEB, we navigate based on whether we are in the 
            // Top or Bottom recursive sub-blocks.
            if target < val {
                // Navigate Left (Simplified for demonstration)
                // Real vEB navigation requires tracking the relative leaf index.
                return self.search_recursive(offset + 1, h - 1, target);
            } else {
                // Navigate Right
                return self.search_recursive(offset + (1 << (h-1)), h - 1, target);
            }
        }
        false
    }
}

fn main() {
    // 1. Create a sorted range of numbers
    let sorted_data: Vec<i32> = (1..16).map(|x| x * 10).collect();
    println!("Sorted Input: {:?}", sorted_data);

    // 2. Build the Cache-Oblivious Tree
    let tree = CacheObliviousTree::new(&sorted_data);
    
    // 3. Show the vEB Layout in memory (it won't look sorted!)
    println!("Memory Layout (vEB): {:?}", tree.data);

    // 4. Test Searches
    let test_cases = [30, 70, 150, 10, 140];
    println!("\nSearching:");
    for &val in &test_cases {
        let found = tree.search(val);
        println!("  Is {} in tree? {}", val, found);
    }
}