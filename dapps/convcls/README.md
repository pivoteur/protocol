# `convcls`

Converts an old-style close pivot table to the new-style (with gain 10% values),
using the open pivot table as a data-source to fill in the missing fields for
the new pivot table.

## Usage

> `$ convcls <open pivot table> <old close pivot table>`

* [src](../../quizzes/src/quiz08/d_convcls/mod.rs)

-----

## Revision History

* 1.1.1, 2026-12-20: added debugging information for creating new close pivots
* 1.1.0, 2026-11-30: Dttm-type to represent dates in library Pivot-types
* 1.0.9, 2026-11-01: Revised revision numbering; blockchain enum uses strum
* 1.08, 2026-09-07: Old close pivot table `gain` column is CommaFloat
* 1.07, 2026-09-07: Old close pivot table `new_to_actual` column is CommaFloat
* 1.06, 2026-09-01: corrected vol calculation
* 1.05, 2026-08-31: computes `vol` from other columns, does not require presence
* 1.04, 2026-08-14: now calculates `opened` field value if not provided
* 1.03, 2026-08-10: added `opened`-column to close pivot
* 1.02, 2026-07-29: library-upgrades
* 1.01, 2026-07-05: use CLAP to process arguments and for usage-documentation
* 1.00, 2026-06-06: release

