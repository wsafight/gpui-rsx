use crate::{BodyAnalysis, MacroCall, RustAnalysis};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Default)]
struct CallRanges {
    literals: Vec<usize>,
    diagnostics: Vec<usize>,
    class_tokens: Vec<usize>,
}

pub(crate) struct ReuseIndex<'a> {
    previous: &'a RustAnalysis,
    bodies: HashMap<(&'a str, &'a str), usize>,
    ranges: Vec<CallRanges>,
}

impl<'a> ReuseIndex<'a> {
    pub(crate) fn new(source: &'a str, previous: &'a RustAnalysis) -> Self {
        let mut bodies = HashMap::with_capacity(previous.calls.len());
        for (index, call) in previous.calls.iter().enumerate() {
            if let Some(body) = source.get(call.start..call.end) {
                bodies.entry((call.name.as_str(), body)).or_insert(index);
            }
        }
        if previous.body_analyses.len() == previous.calls.len() {
            return Self {
                previous,
                bodies,
                ranges: Vec::new(),
            };
        }
        let mut order: Vec<_> = (0..previous.calls.len()).collect();
        order.sort_by_key(|&index| {
            let call = &previous.calls[index];
            (call.start, std::cmp::Reverse(call.end))
        });
        let mut parents = vec![None; previous.calls.len()];
        let mut stack: Vec<usize> = Vec::new();
        for &index in &order {
            let call = &previous.calls[index];
            while stack.last().is_some_and(|&parent| {
                let outer = &previous.calls[parent];
                call.start > outer.end || call.end > outer.end
            }) {
                stack.pop();
            }
            parents[index] = stack.last().copied();
            stack.push(index);
        }
        let owner = |start, end| {
            let position = order.partition_point(|&index| previous.calls[index].start <= start);
            let mut candidate = position.checked_sub(1).map(|position| order[position]);
            while let Some(index) = candidate {
                let call = &previous.calls[index];
                if start >= call.start && end <= call.end {
                    return Some(index);
                }
                candidate = parents[index];
            }
            None
        };
        let mut ranges: Vec<CallRanges> = (0..previous.calls.len())
            .map(|_| Default::default())
            .collect();
        for (index, &(start, end)) in previous.literals.iter().enumerate() {
            if let Some(call) = owner(start, end) {
                ranges[call].literals.push(index);
            }
        }
        for (index, diagnostic) in previous.diagnostics.iter().enumerate() {
            if let Some(call) = owner(diagnostic.start, diagnostic.end) {
                ranges[call].diagnostics.push(index);
            }
        }
        for (index, token) in previous.class_tokens.iter().enumerate() {
            if let Some(call) = owner(token.start, token.end) {
                ranges[call].class_tokens.push(index);
            }
        }
        Self {
            previous,
            bodies,
            ranges,
        }
    }

    pub(crate) fn get_relative(&self, call: &MacroCall, body: &str) -> Option<Arc<BodyAnalysis>> {
        let &index = self.bodies.get(&(call.name.as_str(), body))?;
        if let Some(cached) = self.previous.body_analyses.get(index) {
            return Some(Arc::clone(cached));
        }
        let previous_start = self.previous.calls[index].start;
        let ranges = &self.ranges[index];
        Some(Arc::new(BodyAnalysis {
            literals: ranges
                .literals
                .iter()
                .map(|&index| {
                    let (start, end) = self.previous.literals[index];
                    (start - previous_start, end - previous_start)
                })
                .collect(),
            diagnostics: ranges
                .diagnostics
                .iter()
                .map(|&index| {
                    let mut diagnostic = self.previous.diagnostics[index].clone();
                    diagnostic.start -= previous_start;
                    diagnostic.end -= previous_start;
                    diagnostic
                })
                .collect(),
            class_tokens: ranges
                .class_tokens
                .iter()
                .map(|&index| {
                    let mut token = self.previous.class_tokens[index].clone();
                    token.start -= previous_start;
                    token.end -= previous_start;
                    token
                })
                .collect(),
        }))
    }
}

#[cfg(test)]
mod tests;
