import {Tile, TileData} from "./Tile";

import { Container } from "@pixi/react";

const Room: React.FC<{ tiles: TileData[] }> = ({ tiles }) => {
  return (
    <Container position={[0, 0]}>
      {tiles.map((tile, index) => (
        <Tile key={index} x={tile.x} y={tile.y} id={tile.id} />
      ))}
    </Container>
  );
};

export default Room;
