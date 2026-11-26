//! The report of export version 2 (FX-MEAS2, FX-MEAS request 6) of a test whose deciding line is
//! in a pack's group file, written by hand from the record and its test file, byte for byte.
//!
//! - [`TEXT_RUN_GROUP_FAIL`]: `fixtures/s9/measurements/group_fail.run.jsonl` (record version 3,
//!   `nova_base` of `fixtures/s8/multi_profile`), the run of
//!   `fixtures/s9/measurements/group_fail.hbt`: the window of `lab.check_voltage` (line 10 of the
//!   pack's `commands/check.hbt`) fails with 3.3 V measured. The header lists the pack `lab`, not
//!   that file, so the run holds no copy of it.
//! - [`GROUP_FAIL_CSV`] and [`GROUP_FAIL_JUNIT`]: its CSV (CRLF, written here as the escape
//!   `\r\n`) and JUnit XML (LF). The failed row names line 10 with the value and the origin its
//!   verdict line recorded; its `expected` is empty, for no copy holds the line's text.

/// The hand record `group_fail` (record version 3).
pub const TEXT_RUN_GROUP_FAIL: &str =
    include_str!("../../../../fixtures/s9/measurements/group_fail.run.jsonl");

/// The test file of `group_fail`, the run's copy of the input `GROUP_FAIL_TEST_HEX`.
pub const TEXT_GROUP_FAIL_TEST: &str =
    include_str!("../../../../fixtures/s9/measurements/group_fail.hbt");

/// The digest of `group_fail.hbt` without its `sha256:`, the name of its copy in a run's inputs.
pub const GROUP_FAIL_TEST_HEX: &str =
    "4d05f2c2f649a47370d5e93dca55ba71f64682e32e01cbeb56bd40e0b2dc889d";

/// The CSV of export version 2 of `group_fail`, by hand.
pub const GROUP_FAIL_CSV: &str = concat!(
    "export_version,kind,source,rehearsal,file,line,id,title,verdict,reason,checks,verification,dut,dut_digest,dut_model,evidence_line,expected,observed,origin\r\n",
    "2,test,simulated,false,tests/group_fail.hbt,4,group_fail,Test point in a pack group,fail,,1,,nova_base,sha256:626f6a4becce31129d668912cd7e962fcb87e3b52c8ff8616d3faae65bf64e02,sha256:3b450a19dd59bce020d15387b4cafd354a95b5f76f495bdb1ea459c77de5748c,10,,3.3 V,measured\r\n",
);

/// The JUnit XML of export version 2 of `group_fail`, by hand.
pub const GROUP_FAIL_JUNIT: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
    "<testsuite name=\"hbs [simulated]\" tests=\"1\" failures=\"1\" errors=\"0\" skipped=\"0\">\n",
    "  <properties>\n",
    "    <property name=\"export_version\" value=\"2\"/>\n",
    "    <property name=\"run\" value=\"00000001\"/>\n",
    "    <property name=\"clock\" value=\"virtual\"/>\n",
    "    <property name=\"dut\" value=\"nova_base\"/>\n",
    "    <property name=\"dut_digest\" value=\"sha256:626f6a4becce31129d668912cd7e962fcb87e3b52c8ff8616d3faae65bf64e02\"/>\n",
    "    <property name=\"dut_model\" value=\"sha256:3b450a19dd59bce020d15387b4cafd354a95b5f76f495bdb1ea459c77de5748c\"/>\n",
    "  </properties>\n",
    "  <testcase classname=\"hbs.id\" name=\"group_fail\" file=\"tests/group_fail.hbt\" title=\"Test point in a pack group\" line=\"4\" checks=\"1\">\n",
    "    <failure type=\"fail\" evidence_line=\"10\" expected=\"\" observed=\"3.3 V\" origin=\"measured\"/>\n",
    "  </testcase>\n",
    "</testsuite>\n",
);
