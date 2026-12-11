#[derive(Debug)]
enum OrderStatus {
    Pending,
    Paid { amount: f64 },
    Shipped { tracking_number: String },
    Cancelled { reason: String },
}

enum OrderEvent {
    PaymentReceived { amount: f64 },
    ItemShipped { tracking_number: String },
    CustomerCancelled,
    RefundRequested,
}

#[derive(Debug)]
enum PaymentMethod {
    CreditCard { number: String, cvv: String },
    PayPal { email: String },
    CashOnDelivery,
}

#[derive(Debug)]
struct Order {
    id: u64,
    customer_name: String,
    status: OrderStatus,
    payment_method: PaymentMethod,
}

impl Order {
    fn new(id: u64, customer_name: String, payment_method: PaymentMethod) -> Self {
        Self {
            id,
            customer_name,
            payment_method,
            status: OrderStatus::Pending,
        }
    }

    fn process_event(&mut self, event: OrderEvent) -> Result<(), String> {
        let new_status_res = match (&self.status, event) {
            (OrderStatus::Pending, OrderEvent::PaymentReceived { amount }) => {
                Ok(OrderStatus::Paid { amount })
            }
            (OrderStatus::Paid { .. }, OrderEvent::ItemShipped { tracking_number }) => {
                Ok(OrderStatus::Shipped { tracking_number })
            }
            (OrderStatus::Paid { .. } | OrderStatus::Pending, OrderEvent::CustomerCancelled) => {
                Ok(OrderStatus::Cancelled {
                    reason: "User cancelled the order".to_string(),
                })
            }
            (OrderStatus::Paid { .. }, OrderEvent::RefundRequested) => Ok(OrderStatus::Cancelled {
                reason: "User requested a refund".to_string(),
            }),
            (
                OrderStatus::Pending,
                OrderEvent::ItemShipped { .. } | OrderEvent::RefundRequested,
            ) => Err("No payment received yet!".to_string()),
            (OrderStatus::Paid { .. }, OrderEvent::PaymentReceived { .. }) => {
                Err("Payment already received!".to_string())
            }
            // допускам, че cancelled и shipped са финални състояния
            (OrderStatus::Cancelled { .. }, ..) => Err("Order already cancelled!".to_string()),
            (OrderStatus::Shipped { .. }, ..) => Err("Order already shipped!".to_string()),
        };

        match new_status_res {
            Ok(status) => {
                self.status = status;
                Ok(())
            }
            Err(msg) => Err(msg),
        }
    }

    fn log_process_event(&mut self, event: OrderEvent) {
        match self.process_event(event) {
            Ok(..) => println!("Ok"),
            Err(msg) => println!("{msg}"),
        }
    }
}

fn main() {
    let mut order = Order::new(
        1,
        "John".to_string(),
        PaymentMethod::PayPal {
            email: "john@gmail.com".to_string(),
        },
    );

    order.log_process_event(OrderEvent::RefundRequested); // no payment yet
    order.log_process_event(OrderEvent::ItemShipped {
        tracking_number: "123".to_string(),
    }); // no payment yet

    order.log_process_event(OrderEvent::PaymentReceived { amount: 100.0 }); // Ok
    order.log_process_event(OrderEvent::PaymentReceived { amount: 100.0 }); // payment already received

    order.log_process_event(OrderEvent::CustomerCancelled); // Ok
    order.log_process_event(OrderEvent::CustomerCancelled); // order already cancelled

    let mut order = Order::new(
        2,
        "John2".to_string(),
        PaymentMethod::CreditCard {
            number: "000".to_string(),
            cvv: "000".to_string(),
        },
    );

    order.log_process_event(OrderEvent::PaymentReceived { amount: 100.0 }); // Ok
    order.log_process_event(OrderEvent::ItemShipped {
        tracking_number: "123".to_string(),
    }); // Ok

    order.log_process_event(OrderEvent::ItemShipped {
        tracking_number: "123".to_string(),
    }); // order already shipped
}
