import { NineSlicePlane } from "@pixi/react";

export interface PlayerStatsData {
  x: number;
  y: number;
  id: number;
}

const PlayerStats = () => {
  <NineSlicePlane
    anchor={[200, 100]}
    pivot={[200, 100]}
    leftWidth={50}
    topHeight={30}
    rightWidth={60}
    bottomHeight={180}
    width={400}
    height={300}
    x={250}
    y={120}
    image="/pixi-react/img/speech-bubble.png"
  />;
};
