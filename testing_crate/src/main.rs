#[macro_use]
extern crate definitions;

#[derive(Hello, Uppercase)]
#[public]
struct Example {
    name: String,
    id: u32,
}

fn main() {
    let e = Example {
        name: "foo".into(),
        id: 3,
    };
    e.hello_world();
    e.uppercase();
    Example::testing_testing();
    Example::greet();
}
