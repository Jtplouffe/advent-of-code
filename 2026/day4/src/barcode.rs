pub struct Barcode<'s> {
    barcode: &'s str,
}

impl<'s> Barcode<'s> {
    pub fn new(barcode: &'s str) -> Self {
        Self { barcode }
    }

    pub fn instruction_count(&self) -> usize {
        // For each possible bucket size, try fitting in a bucket
        'bucket_sizes: for bucket_size in 1..=self.barcode.len() {
            let mut bucket = vec!['?'; bucket_size];

            for (index, char) in self.barcode.chars().enumerate() {
                if char == '?' {
                    continue;
                }

                let current_bucket_char = bucket[index % bucket_size];
                if current_bucket_char != '?' && current_bucket_char != char {
                    // Conflict: bucket already has another char set, which conflicts with the current char, so bucket size will not work.
                    continue 'bucket_sizes;
                }

                bucket[index % bucket_size] = char
            }

            // Every barcode char matches a pattern in the bucket, ideal size found
            return bucket_size;
        }

        unreachable!()
    }
}
