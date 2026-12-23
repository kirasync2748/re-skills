---
name: rtos-task-table-recovery
description: "Use when the user wants to identify FreeRTOS, Zephyr, ThreadX, or RT-Thread task creation calls, entry functions, stack sizes, and IPC primitives."
---

# RTOS Task Table Recovery

## Overview

Recovers the runtime task/thread architecture of embedded firmware running an RTOS (`FreeRTOS`, `Zephyr`, `ThreadX`, `RT-Thread`, `uC/OS`) by locating task-creation call sites, task name strings, entry function pointers, stack sizes, priorities, and queue/mutex objects.

**Tools:** `Ghidra`, `objdump`, `strings`, `rizin`, `python3`

**Not for:** Linux userland multithreading analysis or claiming live runtime scheduling order without execution traces.

## Workflow

1. Compute `SHA-256`, load firmware at the confirmed flash base, and search `.rodata`/strings for RTOS markers (`xTaskCreate`, `vTaskStartScheduler`, `FreeRTOS`, `k_thread_create`, `tx_thread_create`, `rt_thread_init`, `"IDLE"`, `"Tmr Svc"`).
2. Anchor on known scheduler bootstrap or assertion strings (e.g., `tasks.c`, `queue.c`) to identify `xTaskCreate` / `xTaskCreateStatic` (or RTOS equivalent) wrapper addresses.
3. Inspect every caller of the task-creation function, recording the task entry pointer, string name, stack depth (words vs bytes!), parameter pointer, and priority.
4. Catalog adjacent IPC setup calls (`xQueueCreate`, `xSemaphoreCreate*`, `xEventGroupCreate`, software timers) to link producer/consumer tasks.
5. Tag inferred wrapper or task names as `Inferred` and note unverified dynamic tasks created inside callbacks.

## Output Format

```markdown
# RTOS Task Map: <firmware>

## Context
- **SHA-256:** `<hash>`
- **Detected RTOS:** `<FreeRTOS / Zephyr / ThreadX / RT-Thread>` (`Verified` / `Inferred`)
- **Task Create Wrapper:** `0x<addr>`

## Tasks
| Task Name | Entry VA | Stack | Priority | Call Site VA | IPC / Notes |
| --- | --- | --- | --- | --- | --- |
| `<name>` | `0x<fn>` | `<size>` | `<prio>` | `0x<call>` | `<queue / mutex / role>` |
```

## Common Pitfalls

- Do not confuse FreeRTOS stack depth units (`StackType_t` words—4 bytes each on 32-bit ARM) with bytes.
- Do not miss static allocation helpers (`xTaskCreateStatic`) alongside dynamic `xTaskCreate`.
- Do not assume task names are always kept in RAM; stripped/config-reduced builds (`configMAX_TASK_NAME_LEN`) may truncate or omit strings.
- Do not overlook timer daemon (`Tmr Svc`) callbacks and ISR-deferred handlers (`xQueueSendFromISR`) that act like hidden tasks.
