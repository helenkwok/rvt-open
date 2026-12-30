- **Render appearances say which partitions were not read.** On a file with
  a partition over the stream limit (`--max-stream-bytes`), the materials
  and appearance assets it holds were left out of `rvt-ifc --appearance` and
  `rvt::appearance::read` without a word. `unread` now lists each such
  partition, under element id 0 with the partition's name as its class, which
  stands for all that is only there. It also lists each material or asset with
  an older copy in a partition that was read, left out because its current
  record may be in one that was not.
