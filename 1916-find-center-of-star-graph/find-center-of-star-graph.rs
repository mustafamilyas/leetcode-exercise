impl Solution {
    pub fn find_center(edges: Vec<Vec<i32>>) -> i32 {
        let first = edges.get(0).expect("Should have at least three");
        let second = edges.get(1).expect("Should have at least three");
        if first[0] == second[0] || first[0] == second[1] {
            first[0]
        } else {
            first[1]
        }
    }
}