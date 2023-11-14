

Any surface that is floors surrounded by walls is a room 

Rooms are sent to the frontend after being chunked up 


I need a better structure for my Dungeon Structure 

The basic Idea is as such 

A Dungeon is composed of multiple floors, each floor is represented as a 2D array of tiles where each tile can be a different type depending on the enum 

A floor can have multiple rooms, a room is represented as a square region of floor tiles surrounding by wall tiles within the array of tiles 

A room can have multiple corridors attached; these corridors connect to other rooms, and every corridor should have a door attached, these doors should be linked to one and other such that if there is a corridor connecting room a -> room b the doors for the corridor should be linked such that when the door for room a is opened, the corresponding door for room b is also opened 

Rooms can have different enums which determine their type, rooms can have entities in them which are not tiles themselves but navigate the 2D array of tiles, an entity must be within a room, an entity can never be outside of a room or corridor

Entities can also be of multiple types, enemies, players, items etc 

Look over my codebase and give me an example of how to implement this 