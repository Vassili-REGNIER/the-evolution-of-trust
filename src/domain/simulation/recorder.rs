use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufWriter, Result, Write};

use crate::domain::simulation::world::World;

/// Handles the persistence of simulation data
pub struct SimulationRecorder {
    writer: BufWriter<File>, // Uses a BufWriter to optimize I/O operations
}

impl SimulationRecorder {
    /// Initializes a new recorder
    pub fn new(file_path: &str) -> Result<Self> {
        let file = File::create(file_path)?;
        let mut writer = BufWriter::new(file);

        // Write the CSV header line
        writeln!(writer, "generation,strategy_name,agent_count,total_energy")?;

        Ok(Self { writer })
    }

    /// Extracts statistics from the current generation and writes them to the buffer
    pub fn record_generation(&mut self, world: &World) -> Result<()> {
        let generation = world.generation_number;

        // Aggregate data from the population
        let mut strategy_stats = BTreeMap::new();
        for agent in &world.population.agents {
            let stats = strategy_stats
                .entry(agent.strategy_id)
                .or_insert((0, 0_u64));
            stats.0 += 1;
            stats.1 += u64::from(agent.energy);
        }

        // Write a row for each strategy
        for (strategy_id, (count, energy)) in strategy_stats {
            let strategy_name = &world.strategies[strategy_id].name;

            // Format: generation,strategy_name,agent_count,total_energy
            writeln!(self.writer, "{generation},{strategy_name},{count},{energy}",)?;
        }

        Ok(())
    }

    /// Forces the buffer to flush remaining data to the disk
    pub fn finish(&mut self) -> Result<()> {
        self.writer.flush()
    }
}
