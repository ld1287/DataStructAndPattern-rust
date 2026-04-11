trait ReportGenerator {
    fn generate_report(&self) {
        self.gather_data();
        self.format_data();
        self.produce_output();
    }
    fn gather_data(&self);
    fn format_data(&self);
    fn produce_output(&self);
}

struct PdfReport;

impl ReportGenerator for PdfReport {
    fn gather_data(&self) {
        println!("Gathering data for PDF report ...");
    }
    fn format_data(&self) {
        println!("Formatting data for PDF report ...");
    }
    fn produce_output(&self) {
        println!("Producing PDF report output ...");
    }
}

struct CsvReport;

impl ReportGenerator for CsvReport {
    fn gather_data(&self) {
        println!("Gathering data for CSV report ...");
    }
    fn format_data(&self) {
        println!("Formatting data for CSV report ...");
    }
    fn produce_output(&self) {
        println!("Producing CSV report output ...");
    }
}

#[test]
fn test_report_generator() {
    let pdf_report = PdfReport;
    let csv_report = CsvReport;
    pdf_report.generate_report();
    csv_report.generate_report();
}
