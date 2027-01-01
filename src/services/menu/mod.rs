/// A dish customers can order.
#[derive(Debug, Clone)]
pub struct MenuItem {
    pub id: String,
    pub title: String,
    /// Price in kobo, so money is never stored as a fraction.
    pub price: u64,
}

impl MenuItem {
    fn new(id: &str, title: &str, price: u64) -> Self {
        Self {
            id: id.to_string(),
            title: title.to_string(),
            price,
        }
    }
}

/// Owns the dishes and their prices.
pub struct MenuService {
    items: Vec<MenuItem>,
}

impl MenuService {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        // TODO: load from the database
        Self {
            items: vec![
                MenuItem::new("rice", "Jollof rice", 250_000),
                MenuItem::new("chicken", "Grilled chicken", 300_000),
                MenuItem::new("juice", "Orange juice", 100_000),
            ],
        }
    }

    pub fn items(&self) -> &[MenuItem] {
        &self.items
    }
}

/// Formats kobo as naira, such as `₦2,500` or `₦2,500.50`.
pub fn format_naira(kobo: u64) -> String {
    let digits = (kobo / 100).to_string();
    let mut naira = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            naira.push(',');
        }
        naira.push(digit);
    }

    match kobo % 100 {
        0 => format!("₦{naira}"),
        rest => format!("₦{naira}.{rest:02}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_kobo_as_naira() {
        assert_eq!(format_naira(0), "₦0");
        assert_eq!(format_naira(50_000), "₦500");
        assert_eq!(format_naira(250_000), "₦2,500");
        assert_eq!(format_naira(123_456_705), "₦1,234,567.05");
    }
}
