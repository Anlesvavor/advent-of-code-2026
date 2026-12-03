use std::fs;

pub mod lib {
    use std::fs;

    pub enum DataSource {
        Example(u32),
        Input(u32)
    }

    impl DataSource {
        fn path(&self) -> String {
            match self {
                DataSource::Example(n) => format!("data/examples/{}.txt", n),
                DataSource::Input(n) => format!("data/inputs/{}.txt", n)
            }
        }

        pub fn read_to_string(&self) -> std::io::Result<String> {
            fs::read_to_string(self.path())
        }
    }
}