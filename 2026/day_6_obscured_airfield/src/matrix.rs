pub struct Matrix<T, const N: usize> {
    height: usize,
    width: usize,
    data: [T; N],
}

//apparently idiomatic rust is to only declare trait bounds on the implementation
impl<T: Default + Copy, const N: usize> Matrix<T, N> {
    pub fn new(height: usize, width: usize) -> Self {
        assert_eq!(height * width, N);
        Self {
            height: height,
            width: width,
            data: [T::default(); N],
        }
    }

    // column major
    fn get_idx(&self, row: usize, col: usize) -> usize {
        self.height * col + row
    }

    pub fn get(&self, row: usize, col: usize) -> Option<&T> {
        self.data.get(self.get_idx(row, col))
    }

    pub fn dim(&self) -> (usize, usize) {
        (self.height, self.width)
    }

    fn get_mut(&mut self, row: usize, col: usize) -> Option<&mut T> {
        let idx = self.get_idx(row, col);
        self.data.get_mut(idx)
    }

    pub fn set(&mut self, row: usize, col: usize, val: T) {
        if let Some(ptr) = self.get_mut(row, col) {
            *ptr = val;
        }
    }
}
