use ignore::WalkBuilder;
use std::path::Path;

#[derive(Debug)]
pub struct RepoStats{

    pub files:usize,
    pub directories:usize,
    pub lines:usize,
    pub code_lines:usize,
    pub largest_directory:String,
}

pub fn get_stats(
    path:&Path
)->RepoStats{

    let mut files=0;
    let mut dirs=0;
    let mut total_lines=0;
    let mut code_lines=0;

    let mut largest=
        String::new();

    let mut largest_count=0;

    let walker = WalkBuilder::new(path)
        .hidden(false)
        .ignore(false)
        .git_ignore(false)
        .git_exclude(false)
        .git_global(false)
        .build();

    for entry in walker{

        let entry=match entry{
            Ok(v)=>v,
            Err(_)=>continue
        };

        let p=entry.path();

        if p.is_dir(){

            dirs+=1;

            let count=
                std::fs::read_dir(p)
                .map(|v|
                    v.count()
                )
                .unwrap_or(0);

            if count>
                largest_count
            {

                largest_count=
                    count;

                largest=
                    p.display()
                    .to_string();
            }
        }

        if p.is_file(){

            files+=1;

            if let Ok(content)=
                std::fs::read_to_string(
                    p
                )
            {

                let lines=
                    content
                    .lines()
                    .count();

                total_lines+=
                    lines;

                code_lines+=
                    content
                    .lines()
                    .filter(
                        |v|
                        !v.trim()
                        .is_empty()
                    )
                    .count();
            }
        }
    }

    RepoStats{

        files,
        directories:dirs,
        lines:total_lines,
        code_lines,
        largest_directory:
            largest
    }
}