import { Search, type LucideIcon } from "lucide-react";
import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import { Overlay } from "./ui";

export interface Command {
  id: string;
  label: string;
  icon: LucideIcon;
  group: string;
  /** Current state, shown on the right. */
  hint?: string;
  run: () => void;
}

/** Every typed word must appear somewhere in the group or label. */
function matches(command: Command, query: string) {
  const text = `${command.group} ${command.label}`.toLowerCase();
  return query
    .toLowerCase()
    .split(/\s+/)
    .every((word) => text.includes(word));
}

export function CommandPalette({ commands, onClose }: { commands: Command[]; onClose: () => void }) {
  const [query, setQuery] = useState("");
  const [active, setActive] = useState(0);
  const input = useRef<HTMLInputElement>(null);
  const list = useRef<HTMLUListElement>(null);
  const found = commands.filter((c) => matches(c, query));
  const index = Math.min(active, Math.max(0, found.length - 1));

  useEffect(() => input.current?.focus(), []);
  useEffect(() => {
    list.current?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: "nearest" });
  }, [index, query]);

  const run = (command: Command) => {
    onClose();
    command.run();
  };

  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      const step = event.key === "ArrowDown" ? 1 : -1;
      setActive((index + step + found.length) % Math.max(1, found.length));
    } else if (event.key === "Enter" && found[index]) {
      event.preventDefault();
      run(found[index]);
    }
  };

  return (
    <Overlay label="Command palette" placement="top" onClose={onClose}>
      <div className="flex items-center gap-2 border-b border-line-soft px-2.5 py-2">
        <Search size={14} strokeWidth={1.5} className="text-ink-3" />
        <input
          ref={input}
          role="combobox"
          aria-expanded="true"
          aria-controls="commands"
          aria-activedescendant={found[index] ? `command-${found[index].id}` : undefined}
          aria-label="Search commands"
          placeholder="Type a command"
          value={query}
          onChange={(e) => {
            setQuery(e.target.value);
            setActive(0);
          }}
          onKeyDown={onKeyDown}
          className="min-w-0 flex-1 bg-transparent text-[13px] outline-none! placeholder:text-ink-3"
        />
        <kbd className="rounded border border-line px-1 font-mono text-[10px] text-ink-3">Esc</kbd>
      </div>
      <ul ref={list} id="commands" role="listbox" aria-label="Commands" className="min-h-0 flex-1 overflow-y-auto pt-1">
        {found.map((command, i) => (
          <li
            key={command.id}
            id={`command-${command.id}`}
            role="option"
            aria-selected={i === index}
            onPointerMove={() => setActive(i)}
            onClick={() => run(command)}
            className={`flex cursor-pointer items-center gap-2.5 rounded-control px-2.5 py-1.5 ${i === index ? "bg-raised" : ""}`}
          >
            <command.icon size={14} strokeWidth={1.5} className="shrink-0 text-ink-2" />
            <span className="min-w-0 flex-1 truncate text-[13px]">{command.label}</span>
            {command.hint && <span className="font-mono text-[11px] text-ink-2">{command.hint}</span>}
            <span className="w-16 text-right font-mono text-[10.5px] text-ink-3">{command.group}</span>
          </li>
        ))}
        {!found.length && <li className="px-2.5 py-3 text-center text-xs text-ink-3">No matching command</li>}
      </ul>
    </Overlay>
  );
}
