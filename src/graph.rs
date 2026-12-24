use array2d::Array2D;

pub struct Graph<T> {
    adjacency_matrix: Array2D<Option<T>>,
}

impl<T> Graph<T> {
    pub fn new(num_vertices: usize) -> Self {
        Self {
            adjacency_matrix: Array2D::filled_by_row_major(|| None, num_vertices, num_vertices),
        }
    }

    pub fn add_edge(&mut self, v1: usize, v2: usize, ele: T) {
        self.adjacency_matrix[(v1, v2)] = Some(ele);
    }

    pub fn get_neighbours(&self, v1: usize) -> Vec<usize> {
        self.adjacency_matrix
            .row_iter(v1)
            .expect("vertex index out of bounds")
            .enumerate()
            .filter_map(|(i, val)| val.is_some().then_some(i))
            .collect()
    }

    pub fn get_edge_val(&self, v1: usize, v2: usize) -> Option<&T> {
        self.adjacency_matrix[(v1, v2)].as_ref()
    }

    pub fn num_vertices(&self) -> usize {
        self.adjacency_matrix.num_rows()
    }
}

impl<T: Clone> Graph<T> {
    pub fn add_undirected_edge(&mut self, v1: usize, v2: usize, ele: T) {
        self.add_edge(v1, v2, ele.clone());
        self.add_edge(v2, v1, ele);
    }
}
