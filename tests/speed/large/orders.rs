//! A shop: takes orders, works out discounts, taxes and postage, keeps the stock, and reports what was sold.

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Category {
    Books,
    Games,
    Garden,
    Kitchen,
}

impl Category {
    fn name(self) -> &'static str {
        match self {
            Category::Books => "books",
            Category::Games => "games",
            Category::Garden => "garden",
            Category::Kitchen => "kitchen",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Tier {
    Basic,
    Silver,
    Gold,
}

impl Tier {
    fn name(self) -> &'static str {
        match self {
            Tier::Basic => "basic",
            Tier::Silver => "silver",
            Tier::Gold => "gold",
        }
    }

    fn percent(self) -> i64 {
        match self {
            Tier::Basic => 0,
            Tier::Silver => 3,
            Tier::Gold => 7,
        }
    }
}

#[derive(PartialEq, Eq, Hash)]
struct Customer {
    number: usize,
    name: String,
    country: &'static str,
    tier: Tier,
}

#[derive(PartialEq, Eq, Hash)]
struct Product {
    code: String,
    title: String,
    category: Category,
    price: i64,
    weight: i64,
}

struct Item<'a> {
    product: &'a Product,
    quantity: i64,
}

impl Item<'_> {
    fn price(&self) -> i64 {
        self.product.price * self.quantity
    }
}

struct Order<'a> {
    customer: &'a Customer,
    month: i64,
    items: Vec<Item<'a>>,
}

impl Order<'_> {
    fn price(&self) -> i64 {
        self.items.iter().map(Item::price).sum()
    }
}

struct OutOfStock<'a>(&'a Product);

trait Discount {
    fn name(&self) -> &'static str;
    /// How many cents an order gets cheaper.
    fn amount(&self, order: &Order) -> i64;
}

struct LoyaltyDiscount;

impl Discount for LoyaltyDiscount {
    fn name(&self) -> &'static str {
        "loyalty"
    }

    fn amount(&self, order: &Order) -> i64 {
        order.price() * order.customer.tier.percent() / 100
    }
}

struct BulkDiscount {
    quantity: i64,
    percent: i64,
}

impl Discount for BulkDiscount {
    fn name(&self) -> &'static str {
        "bulk"
    }

    fn amount(&self, order: &Order) -> i64 {
        let bulk = order.items.iter().filter(|item| item.quantity >= self.quantity);
        bulk.map(|item| item.price() * self.percent / 100).sum()
    }
}

struct SeasonDiscount {
    category: Category,
    months: HashSet<i64>,
    percent: i64,
}

impl Discount for SeasonDiscount {
    fn name(&self) -> &'static str {
        "season"
    }

    fn amount(&self, order: &Order) -> i64 {
        if !self.months.contains(&order.month) {
            return 0;
        }
        let matching = order.items.iter().filter(|item| item.product.category == self.category);
        matching.map(|item| item.price() * self.percent / 100).sum()
    }
}

struct Invoice<'a> {
    order: Order<'a>,
    discounts: BTreeMap<&'static str, i64>,
    tax: i64,
    postage: i64,
}

impl Invoice<'_> {
    fn net(&self) -> i64 {
        self.order.price() - self.discounts.values().sum::<i64>()
    }

    fn total(&self) -> i64 {
        self.net() + self.tax + self.postage
    }
}

const TAXES: [(&str, i64); 5] = [("AT", 20), ("DE", 19), ("FR", 20), ("JP", 10), ("SE", 25)];

struct Shop<'a> {
    discounts: Vec<Box<dyn Discount>>,
    taxes: HashMap<&'static str, i64>,
    stock: HashMap<&'a str, i64>,
    invoices: Vec<Invoice<'a>>,
    refused: HashMap<&'a str, i64>,
}

impl<'a> Shop<'a> {
    fn new(products: &'a [Product], discounts: Vec<Box<dyn Discount>>) -> Shop<'a> {
        let stock = products.iter().map(|product| (product.code.as_str(), 400)).collect();
        Shop { discounts, taxes: HashMap::from(TAXES), stock, invoices: vec![], refused: HashMap::new() }
    }

    /// Takes all items of an order out of the stock, or none of them.
    fn reserve(&mut self, order: &Order<'a>) -> Result<(), OutOfStock<'a>> {
        let mut needed: HashMap<&str, i64> = HashMap::new();
        for item in &order.items {
            let count = needed.entry(&item.product.code).or_default();
            *count += item.quantity;
            if *count > self.stock[item.product.code.as_str()] {
                return Err(OutOfStock(item.product));
            }
        }
        for (code, quantity) in needed {
            *self.stock.get_mut(code).expect("a known product") -= quantity;
        }
        Ok(())
    }

    fn accept(&mut self, order: Order<'a>) {
        if let Err(OutOfStock(product)) = self.reserve(&order) {
            *self.refused.entry(&product.code).or_default() += 1;
            *self.stock.entry(&product.code).or_default() += 250;
            return;
        }
        let amounts = self.discounts.iter().map(|discount| (discount.name(), discount.amount(&order)));
        let discounts: BTreeMap<&str, i64> = amounts.filter(|&(_, amount)| amount > 0).collect();
        let net = order.price() - discounts.values().sum::<i64>();
        let weight: i64 = order.items.iter().map(|item| item.product.weight * item.quantity).sum();
        let postage = if net >= 10_000 { 0 } else { 490 + 100 * (weight / 1000) };
        let tax = net * self.taxes[order.customer.country] / 100;
        self.invoices.push(Invoice { order, discounts, tax, postage });
    }
}

fn thousands(number: i64) -> String {
    let digits = number.to_string();
    let mut result = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            result.push(',');
        }
        result.push(digit);
    }
    result
}

fn money(cents: i64) -> String {
    format!("{}.{:02}", thousands(cents / 100), cents % 100)
}

fn report(shop: &Shop) {
    let mut sales: HashMap<Category, [i64; 4]> = HashMap::new();
    let mut spent: HashMap<&Customer, i64> = HashMap::new();
    let mut given: BTreeMap<&str, i64> = BTreeMap::new();
    let mut sold: HashMap<&Product, i64> = HashMap::new();
    for invoice in &shop.invoices {
        let order = &invoice.order;
        *spent.entry(order.customer).or_default() += invoice.total();
        for (name, amount) in &invoice.discounts {
            *given.entry(name).or_default() += amount;
        }
        for item in &order.items {
            sales.entry(item.product.category).or_default()[(order.month as usize - 1) / 3] += item.price();
            *sold.entry(item.product).or_default() += item.quantity;
        }
    }

    let titles: String = (1..5).map(|i| format!("{:>16}", format!("quarter {i}"))).collect();
    println!("{:<10}{titles}{:>18}", "sales", "year");
    let mut sales: Vec<(Category, [i64; 4])> = sales.into_iter().collect();
    sales.sort_by_key(|(_, quarters)| Reverse(quarters.iter().sum::<i64>()));
    for (category, quarters) in sales {
        let line: String = quarters.iter().map(|&cents| format!("{:>16}", money(cents))).collect();
        println!("{:<10}{line}{:>18}", category.name(), money(quarters.iter().sum()));
    }
    println!("\nbest customers");
    let mut spent: Vec<(&Customer, i64)> = spent.into_iter().collect();
    spent.sort_by_key(|&(customer, cents)| (Reverse(cents), &customer.name));
    for (customer, cents) in &spent[..5] {
        println!("{:<14} {} {:<7}{:>14}", customer.name, customer.country, customer.tier.name(), money(*cents));
    }
    println!("\nbest products");
    let mut sold: Vec<(&Product, i64)> = sold.into_iter().collect();
    sold.sort_by_key(|&(product, count)| (Reverse(count), &product.code));
    for (product, count) in &sold[..5] {
        let refused = shop.refused.get(product.code.as_str()).unwrap_or(&0);
        println!("{} {:<16}{count:>7}{refused:>5} times out of stock", product.code, product.title);
    }
    println!();
    for (name, cents) in given {
        println!("{name:<10}{:>16}", money(cents));
    }
    let total = money(shop.invoices.iter().map(Invoice::total).sum());
    let (count, refused) = (thousands(shop.invoices.len() as i64), thousands(shop.refused.values().sum()));
    println!("{count} invoices over {total}, {refused} orders refused");
}

struct Random(i64);

impl Random {
    fn below(&mut self, limit: i64) -> i64 {
        self.0 = (self.0 * 1_103_515_245 + 12_345) % (1 << 31);
        (self.0 >> 8) % limit
    }

    fn pick<'a, T>(&mut self, from: &'a [T]) -> &'a T {
        &from[self.below(from.len() as i64) as usize]
    }
}

const TITLES: [(Category, [&str; 2]); 4] = [
    (Category::Books, ["atlas", "novel"]),
    (Category::Games, ["puzzle", "chess set"]),
    (Category::Garden, ["spade", "lantern"]),
    (Category::Kitchen, ["teapot", "pan"]),
];
const ORDERS: i64 = 250_000;

fn main() {
    let mut random = Random(5);
    let mut customers = vec![];
    for last in ["Berg", "Costa", "Dubois", "Eriksen", "Fuchs", "Grant", "Haas", "Ito", "Jansen", "Kaya"] {
        for first in ["Aiko", "Ben", "Clara", "David", "Elif", "Femi", "Greta", "Hugo"] {
            let country = random.pick(&TAXES).0;
            let tier = *random.pick(&[Tier::Basic, Tier::Silver, Tier::Gold]);
            customers.push(Customer { number: customers.len(), name: format!("{first} {last}"), country, tier });
        }
    }
    let mut products = vec![];
    for (category, titles) in TITLES {
        for title in titles {
            for size in ["small", "classic", "folding", "large"] {
                let (price, weight) = (499 + random.below(60) * 100, 100 + random.below(30) * 50);
                let (code, title) = (format!("P{:03}", products.len()), format!("{size} {title}"));
                products.push(Product { code, title, category, price, weight });
            }
        }
    }
    let discounts: Vec<Box<dyn Discount>> = vec![
        Box::new(LoyaltyDiscount),
        Box::new(BulkDiscount { quantity: 5, percent: 10 }),
        Box::new(SeasonDiscount { category: Category::Garden, months: HashSet::from([3, 4, 5]), percent: 15 }),
        Box::new(SeasonDiscount { category: Category::Games, months: HashSet::from([11, 12]), percent: 8 }),
    ];
    let mut shop = Shop::new(&products, discounts);
    for number in 0..ORDERS {
        let mut order = Order { customer: random.pick(&customers), month: number * 12 / ORDERS + 1, items: vec![] };
        for _ in 0..random.below(4) + 1 {
            let limit = random.below(products.len() as i64) + 1;
            let product = &products[random.below(limit) as usize];
            order.items.push(Item { product, quantity: random.below(6) + 1 });
        }
        shop.accept(order);
    }
    report(&shop);
}
