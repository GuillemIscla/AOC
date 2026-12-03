#[derive(Debug)]
pub struct Forest {
    raw: Vec<Vec<char>>,
}

impl Forest {
    pub fn from(raw: Vec<Vec<char>>) -> Forest {
        Forest { raw }
    }

    pub fn count_squares(&self) -> usize {
        self.raw
            .iter()
            .enumerate()
            .map(|(i, line)| {
                line.iter()
                    .enumerate()
                    .map(|(j, char)| {
                        if *char == '#' {
                            self.count_squares_with_vertex(i, j, 0)
                        } else {
                            0
                        }
                    })
                    .sum::<usize>()
            })
            .sum()
    }

    pub fn count_squares_with_rotation(&self) -> usize {
        self.raw
            .iter()
            .enumerate()
            .map(|(i, line)| {
                line.iter()
                    .enumerate()
                    .map(|(j, char)| {
                        if *char == '#' {
                            (0..(self.raw.len() - i))
                                .collect::<Vec<usize>>()
                                .into_iter()
                                .map(|rotation| self.count_squares_with_vertex(i, j, rotation))
                                .sum()
                        } else {
                            0
                        }
                    })
                    .sum::<usize>()
            })
            .sum()
    }

    fn count_squares_with_vertex(&self, i: usize, j: usize, rotation: usize) -> usize {
        self.raw[i]
            .iter()
            .enumerate()
            .map(|(k, _)| {
                if k > j {
                    let side: usize = k.strict_sub(j);
                    if let Some(j_sub_rotation) = j.checked_sub(rotation)
                        && i + side + rotation < self.raw.len()
                        && j + side < self.raw.len()
                        && self.raw[i + rotation][j + side] == '#'
                        && self.raw[i + side][j_sub_rotation] == '#'
                        && self.raw[i + side + rotation][j_sub_rotation + side] == '#'
                    {
                        1
                    } else {
                        0
                    }
                } else {
                    0
                }
            })
            .sum()
    }
}
