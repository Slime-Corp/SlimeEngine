//! What a pass has set for its next draws, and the checks of its own that each draw makes of it.

use std::ops::Range;
use std::sync::Arc;

use crate::bindings::GroupFacts;
use crate::pipeline_facts::PipelineFacts;

/// The most bind groups that a pipeline reads: wgpu's own bound, whatever the adapter offers.
pub(crate) const MOST_GROUPS: usize = 8;

/// The pipeline, the groups and the buffers that a pass has set last. It allocates nothing: what
/// it keeps is shared with the objects set.
#[derive(Debug, Default)]
pub(crate) struct Bound {
    pipeline: Option<Arc<PipelineFacts>>,
    groups: [Option<Arc<GroupFacts>>; MOST_GROUPS],
    /// The label and the size in bytes of the vertex buffer.
    vertices: Option<(Arc<str>, u64)>,
    /// The label and the number of indices of the index buffer.
    indices: Option<(Arc<str>, u32)>,
    /// How many vertices a draw can read, once what is set was checked together; `None` when
    /// something was set since: a draw that follows another then compares its ranges alone.
    checked: Option<u64>,
}

impl Bound {
    pub(crate) fn set_pipeline(&mut self, pipeline: &Arc<PipelineFacts>) {
        self.pipeline = Some(Arc::clone(pipeline));
        self.checked = None;
    }

    /// Sets the group at `index`, in the pass named `pass`, on a device whose limits are `limits`.
    ///
    /// # Panics
    ///
    /// If the device binds no group at `index`.
    #[track_caller]
    pub(crate) fn set_group(
        &mut self,
        index: u32,
        group: &Arc<GroupFacts>,
        limits: &wgpu::Limits,
        pass: &str,
    ) {
        let slot = self
            .groups
            .get_mut(index as usize)
            .filter(|_| index < limits.max_bind_groups);
        let Some(slot) = slot else {
            panic!(
                "the pass `{pass}` binds the group `{}` at @group({index}), where the device \
                 numbers them below {}",
                group.label, limits.max_bind_groups
            );
        };
        *slot = Some(Arc::clone(group));
        self.checked = None;
    }

    pub(crate) fn set_vertices(&mut self, label: &Arc<str>, size: u64) {
        self.vertices = Some((Arc::clone(label), size));
        self.checked = None;
    }

    pub(crate) fn set_indices(&mut self, label: &Arc<str>, count: u32) {
        self.indices = Some((Arc::clone(label), count));
    }

    /// Checks a draw of the range `vertices` in the pass named `pass`.
    ///
    /// # Panics
    ///
    /// As [`RenderPass::draw`](crate::RenderPass::draw) says.
    #[track_caller]
    pub(crate) fn check_draw(&mut self, vertices: &Range<u32>, pass: &str) {
        let readable = self.check_together(pass);
        in_order(vertices, "vertices", pass);
        if u64::from(vertices.end) > readable {
            let (label, _) = self.vertices.as_ref().expect("it bounds the draw");
            panic!(
                "the pass `{pass}` draws the vertices {} to {} of the vertex buffer `{label}`, \
                 which holds {readable}",
                vertices.start, vertices.end
            );
        }
    }

    /// Checks a draw of the range `indices` of the index buffer, for the range `instances`, in the
    /// pass named `pass`.
    ///
    /// # Panics
    ///
    /// As [`RenderPass::draw_indexed`](crate::RenderPass::draw_indexed) says.
    #[track_caller]
    pub(crate) fn check_indexed_draw(
        &mut self,
        indices: &Range<u32>,
        instances: &Range<u32>,
        pass: &str,
    ) {
        self.check_together(pass);
        in_order(indices, "indices", pass);
        in_order(instances, "instances", pass);
        let Some((label, count)) = &self.indices else {
            panic!("the pass `{pass}` draws indices without an index buffer set");
        };
        assert!(
            indices.end <= *count,
            "the pass `{pass}` draws the indices {} to {} of the index buffer `{label}`, which \
             holds {count}",
            indices.start,
            indices.end
        );
    }

    /// Checks that the groups and the vertex buffer set are those that the pipeline reads, unless
    /// that was done since the last was set, and returns how many vertices a draw can read.
    #[track_caller]
    fn check_together(&mut self, pass: &str) -> u64 {
        if let Some(readable) = self.checked {
            return readable;
        }
        let Some(pipeline) = &self.pipeline else {
            panic!("the pass `{pass}` draws without a pipeline set");
        };
        for (index, (layout, group)) in pipeline.layouts.iter().zip(&self.groups).enumerate() {
            // Nothing is read there: a layout without bindings only keeps the number of those after.
            if layout.is_empty() {
                continue;
            }
            let Some(group) = group else {
                panic!(
                    "the pass `{pass}` draws with the pipeline `{}` without the group that it \
                     reads at @group({index}), of the layout `{}`",
                    pipeline.label, layout.label
                );
            };
            assert!(
                layout.takes(&group.layout),
                "the pass `{pass}` draws with the pipeline `{}`, which reads at @group({index}) a \
                 group of the layout `{}`, but binds the group `{}` there, of the layout `{}`, \
                 whose bindings differ",
                pipeline.label,
                layout.label,
                group.label,
                group.layout.label
            );
        }
        let readable = match (pipeline.vertices, &self.vertices) {
            (None, _) => u64::MAX,
            (Some(reach), Some((_, size))) => reach.vertices_in(*size),
            (Some(_), None) => panic!(
                "the pass `{pass}` draws with the pipeline `{}`, which reads vertices, without a \
                 vertex buffer set",
                pipeline.label
            ),
        };
        self.checked = Some(readable);
        readable
    }
}

/// Checks that `range`, of `what`, does not end before it starts.
#[track_caller]
fn in_order(range: &Range<u32>, what: &str, pass: &str) {
    assert!(
        range.start <= range.end,
        "the pass `{pass}` draws the {what} {} to {}, a range that ends before it starts",
        range.start,
        range.end
    );
}
