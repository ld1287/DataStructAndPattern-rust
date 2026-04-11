// use std::time::Duration;

use tokio;

#[async_trait::async_trait]
trait ReportGenerator {
    async fn generate_report(&self);
    async fn gather_data(&self);
    async fn format_data(&self);
    async fn produce_output(&self);
}

struct PdfReport;

#[async_trait::async_trait]
impl ReportGenerator for PdfReport {
    async fn generate_report(&self) {
        println!("Generating PDF report ...");
        self.gather_data().await;
        self.format_data().await;
        self.produce_output().await;
    }
    async fn gather_data(&self) {
        println!("Gathering data for PDF report ...");
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
    }
    async fn format_data(&self) {
        println!("Formatting data for PDF report ...");
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
    }
    async fn produce_output(&self) {
        println!("Producing PDF report output ...");
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
    }
}

#[tokio::main]
async fn main() {
    let pdf_report = PdfReport;
    pdf_report.generate_report().await;
}
