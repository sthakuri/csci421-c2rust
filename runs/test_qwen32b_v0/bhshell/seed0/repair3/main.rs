mod bhshell;
mod input;
mod dynamicarr;

/// Entry point of the application.
/// In C, this was 'int main(void)'.
fn main() {
    bhshell::bhshell_loop();
}
