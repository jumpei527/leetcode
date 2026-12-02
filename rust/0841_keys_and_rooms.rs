use std::collections::VecDeque;

// n = rooms.len()
// m = rooms[i].len()
// Time: O(n + m)
// Space: O(n)
impl Solution {
    pub fn can_visit_all_rooms(rooms: Vec<Vec<i32>>) -> bool {
        let n = rooms.len();
        let mut visit = vec![false; n];
        let mut queue = VecDeque::new();

        visit[0] = true;
        queue.push_back(0);

        let mut count = 0;

        while let Some(room_idx) = queue.pop_front() {
            count += 1;
            for &key in &rooms[room_idx] {
                let key = key as usize;
                if !visit[key] {
                    visit[key] = true;
                    queue.push_back(key);
                }
            }
        }

        count == n
    }
}
