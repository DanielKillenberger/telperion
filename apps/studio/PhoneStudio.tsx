import type { ReactNode } from "react";
import {
  AgeNumber, AgeSlider, GrowOn, Icon, Milestones, Reframe, Replays, SeedLine, StepBack, StepForward, ViewSegment,
  type StageControls,
} from "./Dock";
import { WindPanel } from "./WindPanel";
import { BarButtons, PhoneFoot, Sheet, type BarButton, type Phone } from "./Phone";

/* The single tree's bar and sheets on a phone. A blend has no age or seed of
   its own to set and is always drawn whole, so its bar shows the weights and
   leaves those sheets out, as the desktop's does. */

const titles = { grow: "Grow", light: "Light", motion: "Wind and push", view: "View", menu: "Tree actions", trees: "Trees" } as const;

export function PhoneStudio({ editing, phone, stage, blend, keep, light, push, pushing, colliders, inspecting, menu, edit, closer }: {
  phone: Phone;
  stage: StageControls;
  /** The blend's weights while one is on the canvas. */
  blend: ReactNode | null;
  keep: ReactNode;
  light: ReactNode;
  push: ReactNode;
  pushing: boolean;
  colliders: ReactNode;
  inspecting: boolean;
  menu: ReactNode;
  editing: boolean;
  edit(): void;
  closer(): void;
}) {
  const buttons: BarButton[] = [
    { opens: "light", label: "Light", icon: "sun" },
    { opens: "motion", label: "Wind", icon: "wind", active: pushing ? "push branches on" : undefined },
    { opens: "view", label: "View", icon: "frame", active: inspecting ? "colliders on" : undefined },
  ];
  if (!blend) buttons.unshift({ opens: "grow", label: "Grow", icon: "grow", active: stage.continuing ? "growing on" : undefined });
  const sheets = {
    grow: <>
      <div className="line growth" data-edits><GrowOn {...stage}/><Replays {...stage}/></div>
      <div className="years" data-edits role="group" aria-label="Age in years">
        <StepBack age={stage.age} onChange={stage.setAge}/>
        <Milestones age={stage.age} onChange={stage.setAge}/>
        <StepForward age={stage.age} onChange={stage.setAge}/>
      </div>
      <SeedLine {...stage}/>
    </>,
    light,
    motion: <>{!blend && <WindPanel {...stage}/>}{push}</>,
    view: <>
      {!blend && <div className="line specimen-view"><ViewSegment {...stage}/><Reframe {...stage}/></div>}
      <button onClick={closer}><Icon name="closer"/>Closer</button>
      {colliders}
    </>,
    menu,
    trees: null,
  };
  return <PhoneFoot label="Stage controls" note={stage.progress}
    sheet={phone.sheet && <Sheet key={phone.sheet} title={titles[phone.sheet]} onClose={phone.close}>{sheets[phone.sheet]}</Sheet>}>
    {blend ?? <div className="phone-age"><AgeNumber age={stage.age} onChange={stage.setAge}/>
      <AgeSlider age={stage.age} onChange={stage.setAge} marks={stage.marks}/></div>}
    <BarButtons phone={phone} buttons={buttons}>
      {keep ?? (!editing && <button data-opens="edit" aria-expanded={false} aria-controls="drawer" onClick={edit}>
        <span className="phone-icon"><Icon name="edit"/></span>Shape this tree
      </button>)}
    </BarButtons>
  </PhoneFoot>;
}
