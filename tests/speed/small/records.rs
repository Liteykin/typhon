struct Person {
    name: String,
    age: i64,
    salary: i64,
}

fn main() {
    let person = |i: i64| Person {
        name: format!("p{}", i * 7919 % 100_003),
        age: i * 31 % 80,
        salary: i * 104_729 % 50_021,
    };
    let people: Vec<Box<Person>> = (0..100_000).map(|i| Box::new(person(i))).collect();
    let mut total = 0;
    for _ in 0..4 {
        let mut by_age: Vec<&Person> = people.iter().map(|p| &**p).collect();
        by_age.sort_by_key(|p| (p.age, p.salary));
        let mut by_name: Vec<&Person> = people.iter().map(|p| &**p).collect();
        by_name.sort_by(|a, b| a.name.cmp(&b.name));
        let mut by_pay: Vec<&Person> = people.iter().map(|p| &**p).collect();
        by_pay.sort_by_key(|p| -p.salary);
        total += by_age[500].salary + by_name[500].age + by_pay[500].age;
    }
    println!("{total}");
}
