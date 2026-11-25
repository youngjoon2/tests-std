//! The line report (`export_lines`, FX-MEAS, GEN-R-17) of three reference records, written by
//! hand from the records and their test files, byte for byte. Each row ends in CRLF, written
//! here as the escape `\r\n` (the report is CRLF as the CSV of `export` is).
//!
//! - [`LINES_SUITE`]: `fixtures/s2/runs/suite.run.jsonl` (record version 1) with the run's copy
//!   of `fixtures/s2/example/tests/suite.hbt`: two `let` lines, windows, a hold, `never`,
//!   `always`, a `$name` bound, a repeat, `wait until`, `watch never` and a line an earlier
//!   failure left not evaluated.
//! - [`LINES_SIM_LOST_CUT`]: `fixtures/s7/ports/sim_lost.run.jsonl` (record version 3) with the
//!   copy of `fixtures/s1/project/tests/pass.hbt`: three lines a lost port cut, with the bounds
//!   their conditions write and nothing the record does not hold.
//! - [`LINES_RAILS`]: `fixtures/s9/measurements/rails.run.jsonl` (record version 3) with the
//!   copy of `fixtures/s9/measurements/rails.hbt`: a judging line of a file's setup, a
//!   measurement, bounds through the rail a role feeds (`$dut.role.main.rail.min`), a written
//!   upper bound, a tolerance, a `$name` bound, a failed range and the line it left unrun.

/// The header row of the line report, version 1.
const HEADER: &str = "export_version,source,rehearsal,dut,file,test_line,id,title,n,kind,part,line_file,line,text,mode,name,verdict,reason,value,unit,origin,samples,op,min,min_unit,min_from,max,max_unit,max_from,clock,from_ns,to_ns\r\n";

/// The line report of `suite` (record version 1), by hand.
pub const LINES_SUITE: &str = concat!(
    "export_version,source,rehearsal,dut,file,test_line,id,title,n,kind,part,line_file,line,text,mode,name,verdict,reason,value,unit,origin,samples,op,min,min_unit,min_from,max,max_unit,max_from,clock,from_ns,to_ns\r\n",
    "1,simulated,false,ecu_a,*,13,,Boot windows,12,measurement,body,*,16,let idle = main.current,,idle,,,0,A,measured,,,,,,,,,virtual,0,0\r\n",
    "1,simulated,false,ecu_a,*,13,,Boot windows,21,verdict,body,*,19,\"expect uart.line contains \"\"BOOT OK\"\"\",expect,,pass,,BOOT OK,,measured,1,contains,,,,,,,virtual,300000000,300000000\r\n",
    "1,simulated,false,ecu_a,*,13,,Boot windows,22,measurement,body,*,20,let banner = uart.line,,banner,,,BOOT OK,,measured,,,,,,,,,virtual,300000000,300000000\r\n",
    "1,simulated,false,ecu_a,*,13,,Boot windows,26,verdict,body,*,22,expect main.current in 0.1 A .. 0.5 A for 200 ms,expect,,pass,,0.25,A,measured,4,in,0.1,A,,0.5,A,,virtual,300000000,500000000\r\n",
    "1,simulated,false,ecu_a,*,13,,Boot windows,27,verdict,body,*,23,never bus.frame id=0x7FF,never,,pass,,,,,0,,,,,,,,virtual,,\r\n",
    "1,simulated,false,ecu_a,*,13,,Boot windows,36,verdict,body,*,26,always main.voltage in 11 V .. 13 V,always,,pass,,12,V,measured,6,in,11,V,,13,V,,virtual,1000000000,1500000000\r\n",
    "1,simulated,false,ecu_a,*,13,,Boot windows,38,verdict,body,*,27,expect main.current > $idle,expect,,pass,,0.25,A,measured,1,>,,,$idle,,,,virtual,1500000000,1500000000\r\n",
    "1,simulated,false,ecu_a,*,13,,Boot windows,42,verdict,body,*,30,expect uart.state == open,expect,,pass,,open,,setpoint_readback,1,==,,,,,,,virtual,1500000000,1500000000\r\n",
    "1,simulated,false,ecu_a,*,13,,Boot windows,47,verdict,body,*,30,expect uart.state == open,expect,,pass,,open,,setpoint_readback,1,==,,,,,,,virtual,1500000000,1500000000\r\n",
    "1,simulated,false,ecu_a,*,13,,Boot windows,52,verdict,body,*,30,expect uart.state == open,expect,,pass,,open,,setpoint_readback,1,==,,,,,,,virtual,1500000000,1500000000\r\n",
    "1,simulated,false,ecu_a,*,32,,Ignition glitch,65,verdict,body,*,39,wait until main.current > 1 A timeout 500 ms,wait_until,,fail,,0,A,measured,6,>,1,A,,,,,virtual,1500000000,2000000000\r\n",
    "1,simulated,false,ecu_a,*,32,,Ignition glitch,70,verdict,body,*,36,\"watch never uart.line contains \"\"BOOT OK\"\"\",watch_never,,fail,,BOOT OK,,measured,1,contains,,,,,,,virtual,2300000000,2300000000\r\n",
    "1,simulated,false,ecu_a,*,32,,Ignition glitch,71,verdict,body,*,44,expect main.current < 0.1 A,expect,,not_evaluated,earlier_failure,,,,0,<,,,,0.1,A,,,,\r\n",
);

/// The line report of `sim_lost` of record version 3 (FX-PORT), by hand.
pub const LINES_SIM_LOST_CUT: &str = concat!(
    "export_version,source,rehearsal,dut,file,test_line,id,title,n,kind,part,line_file,line,text,mode,name,verdict,reason,value,unit,origin,samples,op,min,min_unit,min_from,max,max_unit,max_from,clock,from_ns,to_ns\r\n",
    "1,simulated,false,board_a,*,3,,Power on draws nominal current,8,verdict,body,*,9,expect main.current in 0.1 A .. 0.5 A,expect,,not_evaluated,port_lost,,,,0,in,0.1,A,,0.5,A,,,,\r\n",
    "1,simulated,false,board_a,*,3,,Power on draws nominal current,9,verdict,body,*,10,always main.voltage in 11 V .. 13 V,always,,not_evaluated,port_lost,,,,0,in,11,V,,13,V,,,,\r\n",
    "1,simulated,false,board_a,*,3,,Power on draws nominal current,10,verdict,body,*,12,expect main.output == on,expect,,not_evaluated,port_lost,,,,0,==,,,,,,,,,\r\n",
);

/// The line report of `rails` (record version 3, FX-MEAS), by hand.
pub const LINES_RAILS: &str = concat!(
    "export_version,source,rehearsal,dut,file,test_line,id,title,n,kind,part,line_file,line,text,mode,name,verdict,reason,value,unit,origin,samples,op,min,min_unit,min_from,max,max_unit,max_from,clock,from_ns,to_ns\r\n",
    "1,simulated,false,board_a,tests/rails.hbt,,,,7,verdict,setup,tests/rails.hbt,6,expect main.output == on,expect,,pass,,on,,setpoint_readback,1,==,,,,,,,virtual,0,0\r\n",
    "1,simulated,false,board_a,tests/rails.hbt,11,rails,Rail and measurements,12,measurement,body,tests/rails.hbt,14,let floor = main.current,,floor,,,0.25,A,measured,,,,,,,,,virtual,400000000,400000000\r\n",
    "1,simulated,false,board_a,tests/rails.hbt,11,rails,Rail and measurements,14,verdict,body,tests/rails.hbt,15,expect main.voltage in $dut.role.main.rail.min .. $dut.role.main.rail.max,expect,,pass,,12,V,measured,1,in,,,role.main.rail.min,,,role.main.rail.max,virtual,400000000,400000000\r\n",
    "1,simulated,false,board_a,tests/rails.hbt,11,rails,Rail and measurements,16,verdict,body,tests/rails.hbt,16,expect main.current < 0.5 A,expect,,pass,,0.25,A,measured,1,<,,,,0.5,A,,virtual,400000000,400000000\r\n",
    "1,simulated,false,board_a,tests/rails.hbt,11,rails,Rail and measurements,18,verdict,body,tests/rails.hbt,17,expect main.voltage == 12 V +- 5 %,expect,,pass,,12,V,measured,1,==,,,,,,,virtual,400000000,400000000\r\n",
    "1,simulated,false,board_a,tests/rails.hbt,11,rails,Rail and measurements,20,verdict,body,tests/rails.hbt,18,expect main.current >= $floor,expect,,pass,,0.25,A,measured,1,>=,,,$floor,,,,virtual,400000000,400000000\r\n",
    "1,simulated,false,board_a,tests/rails.hbt,11,rails,Rail and measurements,22,verdict,body,tests/rails.hbt,19,expect main.current in 1 A .. 2 A,expect,,fail,,0.25,A,measured,1,in,1,A,,2,A,,virtual,400000000,400000000\r\n",
    "1,simulated,false,board_a,tests/rails.hbt,11,rails,Rail and measurements,23,verdict,body,tests/rails.hbt,20,expect main.output == on,expect,,not_evaluated,earlier_failure,,,,0,==,,,,,,,,,\r\n",
);

/// The header row alone: the report of a record without a judging or measurement line.
pub const LINES_NONE: &str = HEADER;
