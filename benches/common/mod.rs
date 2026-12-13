use graph::*;
pub struct Case {
    pub name: String,
    pub n: usize,
    pub edges: Vec<(VertexId, VertexId)>,
    pub probes: Vec<VertexId>,
}
pub type Value<const V: usize> = (u64, [u8; V]);
impl Case {
    pub fn new(shape: &str, n: usize) -> Self {
        let mut seed = 42u64;
        let mut rand = |limit: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed as usize % limit
        };
        let id = VertexId::from_index;
        let mut edges = Vec::new();
        for i in 1..n {
            let mut edge = |j| edges.push((id(j), id(i)));
            match shape {
                "chain" => edge(i - 1),
                "tree" => edge((i - 1) / 2),
                "skew" => edge(if rand(10) < 8 { 0 } else { rand(i) }),
                "sparse" | "dense" => {
                    for _ in 0..if shape == "dense" { 32 } else { 3 } {
                        edge(rand(i))
                    }
                }
                _ => unreachable!(),
            }
        }
        Self {
            name: format!("{shape}-{n}-{}", edges.len()),
            n,
            edges,
            probes: (0..1024).map(|_| id(rand(n))).collect(),
        }
    }
    pub fn vertices<
        const V: usize,
        const E: usize,
        G: Default + Grow<Value = Value<V>, Edge = [u8; E]>,
    >(
        &self,
    ) -> G {
        let mut g = G::default();
        for i in 0..self.n {
            g.add_vertex(((i % 7 + 1) as u64, [i as u8; V]));
        }
        g
    }
    pub fn connect<const E: usize>(&self, g: &mut impl Grow<Edge = [u8; E]>) {
        for &(u, v) in &self.edges {
            g.add_edge(u, v, [v.index() as u8; E]).unwrap()
        }
    }
    pub fn build<
        const V: usize,
        const E: usize,
        G: Default + Grow<Value = Value<V>, Edge = [u8; E]>,
    >(
        &self,
    ) -> G {
        let mut g = self.vertices();
        self.connect(&mut g);
        g
    }
}
