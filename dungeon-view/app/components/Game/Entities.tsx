import { Sprite } from "@pixi/react";

const tileSize = 32; // Size of each tile, adjust as needed

export interface EntityData {
  x: number;
  y: number;
  id: number;
}

export const Entity: React.FC<EntityData> = ({ x, y, id }) => {
  // const backend = new URL("http://192.0.0.1:3000");
  const imagePath = `/entities/${id}.png`;

  return (
    <Sprite x={x * tileSize} y={y * tileSize} image={imagePath} /> // Adjust x and y to scale as needed
  );
};

// export default Entity;
