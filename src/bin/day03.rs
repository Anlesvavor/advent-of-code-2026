fn main() {}

struct GridItem {
    row: usize,
    col: usize
}

struct Grid {
    dimensions: (usize, usize),
    items: Vec<GridItem>
}

enum Orientation { Horizontal, Vertical }

impl Grid {
    pub fn get_item(&self, row: usize, col: usize) -> &GridItem {
        self.items.get((row * col) + col).unwrap()
    }

    fn get_slice(&self, orientation: Orientation, row: usize, col: usize, amount: usize, offset: usize) -> &[GridItem] {
        let start = ((row * col) + col + offset).clamp(0, self.dimensions.1 - 1);
        let end = (start + amount).clamp(0, self.dimensions.1 - 1);
        &self.items[start..=end]
    }

    pub fn neighbours(&self, grid_item: &GridItem) -> Vec<&GridItem> {
        let mut neighbours = Vec::new();
    }
}

fn part1() -> u32 {

    0
}

