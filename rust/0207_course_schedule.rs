use std::collections::VecDeque;

impl Solution {
    pub fn can_finish(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> bool {
        let n = num_courses as usize;
        let mut graph = vec![vec![]; n];
        let mut indegree = vec![0; n];

        for p in prerequisites {
            let course = p[0] as usize;
            let pre = p[1] as usize;

            graph[pre].push(course);
            indegree[course] += 1;
        }

        let mut queue = VecDeque::new();

        for i in 0..n {
            if indegree[i] == 0 {
                queue.push_back(i);
            }
        }

        let mut count = 0;

        while let Some(course) = queue.pop_front() {
            count += 1;

            for &next in &graph[course] {
                indegree[next] -= 1;

                if indegree[next] == 0 {
                    queue.push_back(next);
                }
            }
        }

        count == n
    }
}
