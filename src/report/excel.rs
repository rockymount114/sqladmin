use crate::models::inventory::InstanceInventory;
use anyhow::{Context, Result};
use rust_xlsxwriter::{Format, FormatBorder, Workbook};
use std::path::Path;
use tracing::info;

/// Export Instance Inventory to formatted Excel workbook (.xlsx).
pub fn generate_inventory_excel(inv: &InstanceInventory, output_path: &Path) -> Result<()> {
    info!("Generating Excel inventory report to {:?}", output_path);

    let mut workbook = Workbook::new();

    // Summary Sheet
    let summary_sheet = workbook.add_worksheet();
    summary_sheet.set_name("Instance Summary")?;

    let header_format = Format::new()
        .set_bold()
        .set_border(FormatBorder::Thin)
        .set_background_color("003366")
        .set_font_color("FFFFFF");

    summary_sheet.write_string_with_format(0, 0, "Property", &header_format)?;
    summary_sheet.write_string_with_format(0, 1, "Value", &header_format)?;

    summary_sheet.write_string(1, 0, "Server Name")?;
    summary_sheet.write_string(1, 1, &inv.server_name)?;

    summary_sheet.write_string(2, 0, "Product Version")?;
    summary_sheet.write_string(2, 1, &inv.product_version)?;

    summary_sheet.write_string(3, 0, "Product Level")?;
    summary_sheet.write_string(3, 1, &inv.product_level)?;

    summary_sheet.write_string(4, 0, "Edition")?;
    summary_sheet.write_string(4, 1, &inv.edition)?;

    summary_sheet.write_string(5, 0, "CPU Core Count")?;
    summary_sheet.write_number(5, 1, inv.total_cpu_count as f64)?;

    summary_sheet.write_string(6, 0, "RAM (GB)")?;
    summary_sheet.write_number(6, 1, inv.total_memory_gb)?;

    // Databases Sheet
    let db_sheet = workbook.add_worksheet();
    db_sheet.set_name("Databases")?;

    let headers = [
        "ID",
        "Name",
        "State",
        "Recovery Model",
        "Size (MB)",
        "Compatibility",
    ];
    for (col, header) in headers.iter().enumerate() {
        db_sheet.write_string_with_format(0, col as u16, *header, &header_format)?;
    }

    for (row, db) in inv.databases.iter().enumerate() {
        let r = (row + 1) as u32;
        db_sheet.write_number(r, 0, db.database_id as f64)?;
        db_sheet.write_string(r, 1, &db.name)?;
        db_sheet.write_string(r, 2, &db.state)?;
        db_sheet.write_string(r, 3, &db.recovery_model)?;
        db_sheet.write_number(r, 4, db.size_mb)?;
        db_sheet.write_number(r, 5, db.compatibility_level as f64)?;
    }

    workbook
        .save(output_path)
        .with_context(|| format!("Failed to save Excel workbook to {:?}", output_path))?;
    Ok(())
}
