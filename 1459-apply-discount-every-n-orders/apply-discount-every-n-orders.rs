use std::collections::HashMap;

struct Cashier {
    n: i32,
    nth: i32,
    discount: i32,
    product_prices: HashMap<i32, i32>,
}


/** 
 * `&self` means the method takes an immutable reference.
 * If you need a mutable reference, change it to `&mut self` instead.
 */
impl Cashier {

    fn new(n: i32, discount: i32, products: Vec<i32>, prices: Vec<i32>) -> Self {
        Self {
            n: n,
            nth: 0,
            discount: discount,
            product_prices: products.into_iter().zip(prices).collect()
        }
    }
    
    fn get_bill(&mut self, product: Vec<i32>, amount: Vec<i32>) -> f64 {
        self.nth += 1;
        let mut current_bills = 0;

        for i in 0..product.len() {
            let price = self.product_prices.get(&product[i]).unwrap();
            current_bills += price * amount[i];
        }

        if self.nth % self.n == 0 {
            let p = f64::from(100 - self.discount) / 100f64;
            f64::from(current_bills) * p 
        } else {
            f64::from(current_bills)
        }
    }
}

/**
 * Your Cashier object will be instantiated and called as such:
 * let obj = Cashier::new(n, discount, products, prices);
 * let ret_1: f64 = obj.get_bill(product, amount);
 */