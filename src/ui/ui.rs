use indicatif::{ProgressBar, ProgressStyle};

pub fn loading(message:&str)->ProgressBar{

    let spinner = ProgressBar::new_spinner();

    spinner.set_style(

        ProgressStyle::default_spinner()

    );

    spinner.enable_steady_tick(
        std::time::Duration::from_millis(80)
    );

    spinner.set_message(
        message.to_string()
    );

    spinner
}