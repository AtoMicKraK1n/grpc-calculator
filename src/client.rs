use proto::admin_client::AdminClient;
use proto::calculator_client::CalculatorClient;
use std::error::Error;
use tonic::metadata::MetadataValue;
use tonic::transport::Channel;
use tonic::{Request, Status};

pub mod proto {
    tonic::include_proto!("calculator");
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let channel = Channel::from_static("http://[::1]:50051").connect().await?;

    let mut calc = CalculatorClient::new(channel.clone());
    let response = calc
        .add(Request::new(proto::CalculationRequest { a: 4, b: 5 }))
        .await?;
    println!("Add result: {}", response.get_ref().result);

    let token: MetadataValue<_> = "Bearer some-secret-token".parse()?;
    let mut admin = AdminClient::with_interceptor(channel, move |mut req: Request<()>| {
        req.metadata_mut().insert("authorization", token.clone());
        Ok::<_, Status>(req)
    });

    let count = admin
        .get_request_count(Request::new(proto::GetCountRequest {}))
        .await?;
    println!("Request count: {}", count.get_ref().count);

    Ok(())
}
