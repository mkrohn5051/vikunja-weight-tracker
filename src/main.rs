use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use plotters::prelude::*;
use chrono::NaiveDateTime;

// Vikunja API structures
#[derive(Debug, Deserialize, Serialize)]
struct Task {
    id: i64,
    title: String,
    description: String,
    done: bool,
    done_at: Option<String>,
    created: String,
}

#[derive(Debug)]
struct WeightEntry {
    week: i32,
    weight: f32,
    date: NaiveDateTime,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🦀 Vikunja Weight Tracker");
    println!("========================\n");

    // Configuration - REPLACE THESE
    let api_token = "REPLACE_WITH_YOUR_VIKUNJA_API_TOKEN";  // ← PASTE YOUR TOKEN HERE
    let vikunja_url = "http://localhost:YOUR_PORT_HERE/api/v1";
    
    // Create HTTP client
    let client = Client::new();
    
    // Fetch all tasks
    println!("📡 Fetching tasks from Vikunja...");
    let response = client
        .get(format!("{}/tasks/all", vikunja_url))
        .header("Authorization", format!("Bearer {}", api_token))
        .send()?;
    
    let tasks: Vec<Task> = response.json()?;
    println!("✅ Found {} tasks\n", tasks.len());
    
    // Parse weight entries
    let mut weights = Vec::new();
    
    for task in &tasks {
        // Look for tasks with "weigh" in title and weight in description
        if task.title.to_lowercase().contains("weigh") && task.done {
            if let Some(weight) = parse_weight(&task.description) {
                if let Some(done_at) = &task.done_at {
                    if let Ok(date) = NaiveDateTime::parse_from_str(done_at, "%Y-%m-%dT%H:%M:%S%.fZ") {
                        weights.push(WeightEntry {
                            week: 0, // We'll calculate this
                            weight,
                            date,
                        });
                    }
                }
            }
        }
    }
    
    // Sort by date
    weights.sort_by_key(|e| e.date);
    
    // Calculate week numbers from first entry
    if let Some(first) = weights.first() {
        let start_date = first.date;
        for entry in &mut weights {
            let days_diff = (entry.date - start_date).num_days();
            entry.week = (days_diff / 7) as i32;
        }
    }
    
    println!("📊 Weight entries found:");
    for entry in &weights {
        println!("  Week {}: {:.1} lbs", entry.week, entry.weight);
    }
    
    // Generate chart
    if !weights.is_empty() {
        println!("\n📈 Generating chart...");
        generate_chart(&weights)?;
        println!("✅ Chart saved to: weight_chart.png");
    } else {
        println!("⚠️  No weight entries found!");
        println!("   Make sure your tasks:");
        println!("   - Have 'weigh' in the title");
        println!("   - Are marked as done");
        println!("   - Have weight in description like '185 lbs' or '185.5'");
    }
    
    Ok(())
}

fn parse_weight(description: &str) -> Option<f32> {
    // Look for patterns like "185 lbs" or "185.5" or "185"
    let words: Vec<&str> = description.split_whitespace().collect();
    
    for (i, word) in words.iter().enumerate() {
        // Try to parse as number
        if let Ok(weight) = word.trim().parse::<f32>() {
            // Check if next word is "lbs" or if this looks like a weight (100-400 range)
            if weight > 100.0 && weight < 400.0 {
                if i + 1 < words.len() && words[i + 1].to_lowercase().starts_with("lb") {
                    return Some(weight);
                } else if weight > 100.0 && weight < 400.0 {
                    return Some(weight);
                }
            }
        }
    }
    None
}

fn generate_chart(weights: &[WeightEntry]) -> Result<(), Box<dyn std::error::Error>> {
    let root = BitMapBackend::new("weight_chart.png", (800, 600)).into_drawing_area();
    root.fill(&WHITE)?;
    
    let max_week = weights.iter().map(|e| e.week).max().unwrap_or(0);
    let min_weight = weights.iter().map(|e| e.weight).fold(f32::INFINITY, f32::min) - 5.0;
    let max_weight = weights.iter().map(|e| e.weight).fold(f32::NEG_INFINITY, f32::max) + 5.0;
    
    let mut chart = ChartBuilder::on(&root)
        .caption("Weight Progress", ("sans-serif", 40))
        .margin(20)
        .x_label_area_size(40)
        .y_label_area_size(50)
        .build_cartesian_2d(0..max_week + 1, min_weight..max_weight)?;
    
    chart.configure_mesh()
        .x_desc("Week")
        .y_desc("Weight (lbs)")
        .draw()?;
    
    // Draw line
    chart.draw_series(LineSeries::new(
        weights.iter().map(|e| (e.week, e.weight)),
        &BLUE,
    ))?;
    
    // Draw points
    chart.draw_series(
        weights.iter().map(|e| Circle::new((e.week, e.weight), 5, BLUE.filled())),
    )?;
    
    root.present()?;
    Ok(())
}
