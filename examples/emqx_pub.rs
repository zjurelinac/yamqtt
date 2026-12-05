// MQTT Fixed header
// 2B

#[allow(unused)]
mod mqtt {
	struct VarInt(u32);

	

	struct Header;

	impl Header {
		
	}

	// Header = first byte + varlen int (1..4)
	// TODO: Read varint

	// 2B | 4B integers => Big endian
	// UTF8 string => 2B length

	// Message (opcode)
	// CONNECT 1 (C => S)
	// CONNACK 2 (S => C)
	// PUBLISH 3 (*)
	// PUBACK 4 (*)
	// PUBREC 5 (*)
	// PUBREL 6 (*)
	// PUBCOMP 7 (*)
	// SUBSCRIBE 8 (C => S)
	// SUBACK 9 (S => C)
	// UNSUBSCRIBE 10 (C => S)
	// UNSUBACK 11 (S => C)
	// PINGREQ 12 (C => S)
	// PINGRESP 13 (S => C)
	// DISCONNECT 14 (*)
	// AUTH 15 (*)
	
	// Flags (Have to be 0 for all except PUBLISH and PUBREL, SUBSCRIBE, UNSUBSCRIBE)
	// PUBLISH => 3: DUP, 2|1: QOS, 0: RETAIN
	// PUBREL => 1: 1
	// SUBSCRIBE => 1: 1
	// UNSUBSCRIBE => 1: 1

	// Packet = Fixed header + [Var header] + Payload

	// Packet identifier field
	// PUBLISH (QoS > 0), PUB*, SUB*, UNSUB*
	// Each time a Client sends a new SUBSCRIBE, UNSUBSCRIBE,or PUBLISH (where QoS > 0) MQTT Control Packet it MUST assign it a non-zero Packet Identifier that is currently unused 
	// Each time a Server sends a new PUBLISH (with QoS > 0) MQTT Control Packet it MUST assign it a non zero Packet Identifier that is currently unused
	// The Packet Identifier becomes available for reuse after the sender has processed the corresponding acknowledgement packet, defined as follows. In the case of a QoS 1 PUBLISH, this is the corresponding PUBACK; in the case of QoS 2 PUBLISH it is PUBCOMP or a PUBREC with a Reason Code of 128 or greater. For SUBSCRIBE or UNSUBSCRIBE it is the corresponding SUBACK or UNSUBACK.
	// Client/server package identifiers are independent

	// Properties
	// Property Length (Varint)
	// List of N properties: Identifier (Varint) + value (of a id-specific type)

	// Prop IDs


	// Reason codes

	// CONNECT
	// Variable header:
	// Proto name, proto level, connect flags, keep alive, properties
	// PROTO NAME = "MQTT" (UTF8-string, 2B len + 4B value)
	// PROTO VER = 5 (1B)
	// CONN FLAGS = UNAME | PWD | WILL RETAIN | WILL QoS | WILL FLAG | CLEAN START | 0
	// if will flag set, payload must contain will props, will topic & will payload
	// KEEP ALIVE = 2B int, time interval in seconds => max time from end of prev transmit to the start of next (1.5x is server's limit for disconnect)

	// Props
	// SESION EXPIRY INTERVAL
	// 
	
	// Flow
	// C => CONNECT
	// if multiple, server should close the connection
}

fn main() {
	// broker.emqx.io

	println!("Foo");

}
