import React from "react";
import "./slider.css";

/** A range input. The part of the track left of the thumb is filled in. */
export default function Slider(props: Readonly<Omit<JSX.IntrinsicElements["input"], "type" | "value" | "min" | "max" | "onChange"> & {
    value: number,
    min: number,
    max: number,
    onChange: (value: number) => void,
}>) {
    const { value, min, max, onChange, className, style, ...rest } = props;
    const fill = max === min ? 0 : (value - min) / (max - min) * 100;

    return <input
        {...rest}
        type="range"
        className={"slider " + (className ?? "")}
        min={min}
        max={max}
        value={value}
        style={{ "--slider-fill": `${Math.max(0, Math.min(100, fill))}%`, ...style } as React.CSSProperties}
        onChange={event => onChange(Number(event.target.value))}
    />
}
