use std::collections::{HashMap, VecDeque};

impl Solution {
    pub fn find_all_recipes(recipes: Vec<String>, ingredients: Vec<Vec<String>>, supplies: Vec<String>) -> Vec<String> {
        let n = recipes.len();
        let mut indegree = vec![0; n];
        let mut graph: HashMap<String, Vec<usize>> = HashMap::new();

        for i in 0..n {
            indegree[i] = ingredients[i].len();

            for ingredient in &ingredients[i] {
                graph.entry(ingredient.clone()).or_default().push(i);
            }
        }

        let mut queue = VecDeque::from(supplies);
        let mut result = vec![];

        while let Some(supply) = queue.pop_front() {
            if let Some(next_recipes) = graph.get(&supply) {
                for &i in next_recipes {
                    indegree[i] -= 1;
                    if indegree[i] == 0 {
                        result.push(recipes[i].clone());
                        queue.push_back(recipes[i].clone());
                    }
                }
            }
        }

        result
    }
}
