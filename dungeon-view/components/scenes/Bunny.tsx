import {useState} from "react";
import {Container, Sprite, Stage, useTick} from "@pixi/react"
import bunnyImage from '../../assets/bunny.png';

let i = 0;
const Bunny = () => {
    const [x, setX] = useState(0);
    const [y, setY] = useState(0);
    const [rotation, setRotation] = useState(0);

    useTick(delta => {
        i += 0.05 * delta;
        setX(Math.sin(i) * 100);
        setY(Math.sin(i / 1.5) * 100);
        setRotation(-10 + Math.sin(i / 10 + Math.PI * 2) * 10);
    });

    return (
        <Sprite
            image={bunnyImage}
            anchor={0.5}
            x={x}
            y={y}
            rotation={rotation}
        />
    );
};

const Bunnies = () => {
    return (
        <Stage width={300} height={300} options={{autoDensity: true, backgroundColor: 0x01262a}}>
            <Container x={150} y={150}>
                <Bunny/>
            </Container>
        </Stage>
    )
}

export default Bunnies;