enum ReportType {
    Pdf,
    Csv,
    Html,
}

trait ReportGenerator {
    fn generate_report(&self);
    fn gather_data(&self);
    fn format_data(&self);
    fn produce_output(&self);
}

impl ReportGenerator for ReportType {
    fn generate_report(&self) {
        match self {
            ReportType::Pdf => {
                println!("Generating PDF report ...");
                self.gather_data();
                self.format_data();
                self.produce_output();
            }
            ReportType::Csv => {
                println!("Generating PDF report ...");
                self.gather_data();
                self.format_data();
                self.produce_output();
            }
            ReportType::Html => {
                println!("Generating HTML report ...");
                self.gather_data();
                self.format_data();
                self.produce_output();
            }
        }
    }
    fn gather_data(&self) {
        println!("Gathering data ...");
    }
    fn format_data(&self) {
        println!("Formatting data ...");
    }
    fn produce_output(&self) {
        println!("Producing output ...");
    }
}

#[test]
fn test_reporttype() {
    let report_type = ReportType::Pdf;
    report_type.generate_report();
}
