/** Turning a vehicle or a tie to lie along the track. Its own module so a train can be drawn without the stage's world. */
import * as T from "three";

const UP = new T.Vector3(), RIGHT = new T.Vector3(), BASIS = new T.Matrix4();
/** Turns +X to run along the track, with the ties level across it. */
export function alignment(dir: T.Vector3, out = new T.Quaternion()) {
  RIGHT.set(-dir.z, 0, dir.x).normalize();
  UP.crossVectors(RIGHT, dir);
  return out.setFromRotationMatrix(BASIS.makeBasis(dir, UP, RIGHT));
}
