# Tidelog routine format, version 1

A routine file carries one or more daily routines between Tidelog apps (Cadence, Teams) and any
other tool. It is plain JSON in UTF-8, usually saved with the extension `.tidelog-routine.json`.
The machine-readable schema is [`tidelog-routine-v1.schema.json`](tidelog-routine-v1.schema.json).

The format is open: anyone may read and write it.

## Example

```json
{
  "format": "tidelog-routine",
  "version": 1,
  "routines": [
    {
      "id": "weekdays",
      "name": "Weekdays",
      "days": ["mon", "tue", "wed", "thu", "fri"],
      "dayStart": "08:30",
      "dayEnd": "23:00",
      "blocks": [
        {
          "name": "Work",
          "category": "work",
          "placement": "fixed",
          "start": "08:30",
          "minutes": 390,
          "pomodoro": {
            "focusMinutes": 25,
            "breakMinutes": 5,
            "longBreakMinutes": 15,
            "longBreakEvery": 4
          }
        },
        { "name": "Lunch", "category": "meal", "placement": "flexible", "minutes": 60 },
        {
          "name": "French",
          "category": "work",
          "placement": "flexible",
          "pomodoro": { "focusMinutes": 25, "breakMinutes": 5, "count": 2 }
        }
      ]
    }
  ]
}
```

## File

| Field      | Type                | Required | Meaning                                                             |
| ---------- | ------------------- | -------- | ------------------------------------------------------------------- |
| `format`   | `"tidelog-routine"` | yes      | Identifies the file.                                                |
| `version`  | integer             | yes      | `1` for this document. A reader rejects a version it does not know. |
| `routines` | array of routines   | yes      | May be empty.                                                       |

## Routine

| Field      | Type                    | Required | Meaning                                                                    |
| ---------- | ----------------------- | -------- | -------------------------------------------------------------------------- |
| `id`       | string                  | yes      | Stable identifier, not empty, unique within the file.                      |
| `name`     | string                  | yes      | Shown to people.                                                           |
| `days`     | array of `mon` to `sun` | yes      | Weekdays the routine applies to, each at most once. May be empty.          |
| `dayStart` | `"HH:MM"`               | no       | When the day begins. Readers default to the first fixed start, or `08:00`. |
| `dayEnd`   | `"HH:MM"`               | no       | When the day must be over. Readers default to `23:00`.                     |
| `blocks`   | array of blocks         | yes      | In the order they happen.                                                  |

Two routines in the same file may not claim the same weekday.

## Block

| Field       | Type                               | Required               | Meaning                                                                                                                                                                  |
| ----------- | ---------------------------------- | ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `name`      | string                             | yes                    | Not empty.                                                                                                                                                               |
| `category`  | `work`, `meal`, `rest`, `personal` | yes                    | Only `work` counts as work time.                                                                                                                                         |
| `placement` | `fixed`, `flexible`, `soft`        | yes                    | `fixed` starts at `start`. `flexible` follows the block before it. `soft` has a preferred `start` but can move. A reader that has no soft blocks treats them as `fixed`. |
| `start`     | `"HH:MM"`                          | for `fixed` and `soft` | Minute of the day. On a `flexible` block it is only a hint.                                                                                                              |
| `minutes`   | integer above 0                    | see below              | Length of the block.                                                                                                                                                     |
| `end`       | `"HH:MM"`                          | no                     | With `start`, another way to give the length. `minutes` wins when both are present.                                                                                      |
| `pomodoro`  | pomodoro                           | no                     | Splits the block in focus sessions.                                                                                                                                      |
| `activity`  | string                             | no                     | Identifier of the activity, so that blocks with different names can share statistics. Readers derive one from `name` when it is missing.                                 |
| `color`     | `"#RRGGBB"`                        | no                     | Color of the activity.                                                                                                                                                   |

A block needs its length: `minutes`, or `start` and `end`, or a `pomodoro` with a `count`.
A block cannot cross midnight.

## Pomodoro

| Field              | Type               | Required | Meaning                                                                    |
| ------------------ | ------------------ | -------- | -------------------------------------------------------------------------- |
| `focusMinutes`     | integer above 0    | yes      | Length of a focus session.                                                 |
| `breakMinutes`     | integer, 0 or more | yes      | Length of a short break.                                                   |
| `longBreakMinutes` | integer, 0 or more | no       | Length of a long break. Defaults to `breakMinutes`.                        |
| `longBreakEvery`   | integer, 0 or more | no       | A long break follows every this many sessions. `0` or missing means never. |
| `count`            | integer above 0    | no       | Number of sessions. Without it the block length decides.                   |

## Extensions and unknown fields

Every object (file, routine, block, pomodoro) may carry fields this document does not define.
A reader must keep them and write them back unchanged when it exports the same routine again.
A field whose name starts with `x-` belongs to one app, for example `x-cadence` holds settings
only Cadence uses:

| `x-cadence` field | Type                       | Meaning                                                      |
| ----------------- | -------------------------- | ------------------------------------------------------------ |
| `mode`            | `plain`, `study`, `review` | What the block opens in Cadence.                             |
| `pushupsOnBreak`  | boolean                    | Asks for push-ups on each break.                             |
| `fullscreenAlarm` | boolean                    | Covers the screen when the block starts. Defaults to `true`. |

## Versioning

A change that an old reader could misread (a new required field, a new meaning for an existing
field) raises `version`. Adding an optional field does not.
