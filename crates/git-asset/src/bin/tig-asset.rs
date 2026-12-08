mod asset_front_door;

fn main() -> std::process::ExitCode {
    asset_front_door::run("tig-asset")
}
