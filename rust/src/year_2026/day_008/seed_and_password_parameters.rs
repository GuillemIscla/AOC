use std::io::{self, ErrorKind};

#[derive(Debug)]
pub struct SeedAndPasswordParameters {
    pub seed: String,
    pub password_start: u64,
    pub password_length: u64,
}

impl SeedAndPasswordParameters {
    pub fn from_str(s: String) -> io::Result<SeedAndPasswordParameters> {
        if let &[seed_raw, password_start_raw, password_length_raw] =
            s.lines().collect::<Vec<&str>>().as_slice()
        {
            let seed = seed_raw.split(" ").collect::<Vec<&str>>()[1].to_owned();
            let password_start = password_start_raw.split(" ").collect::<Vec<&str>>()[2]
                .to_owned()
                .parse()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            let password_length = password_length_raw.split(" ").collect::<Vec<&str>>()[2]
                .to_owned()
                .parse()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

            Ok(SeedAndPasswordParameters {
                seed,
                password_start,
                password_length,
            })
        } else {
            io::Result::Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Invalid input Some({})", s),
            ))
        }
    }
}
